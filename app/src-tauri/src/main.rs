// Wusim 桌面外壳：只管窗口和 Java 内核的生死，界面和业务都在内核里。
//
// 启动流程：
//   1. 找程序目录（current.json 所在）和数据目录，判断是免安装版、安装版还是 AppImage
//   2. 按 current.json 用 runtime/<版本>/ 的 JRE 启动 app/<版本>/wusim-core.jar
//   3. 读内核标准输出里的 WUSIM_READY 行，拿到端口和令牌，把窗口导航到 http://127.0.0.1:端口/
//   4. 没有 WebView2（比如 Windows Server）就不开窗口，让内核用系统浏览器打开界面
//   5. 内核以 42 退出表示要重启（自动更新装好了），外壳重新启动自己
//   6. 新版本内核起不来时，按 current.json 里的 previous 回滚到上一个版本
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use tauri::Manager;

const READY_PREFIX: &str = "WUSIM_READY ";
const EXIT_RESTART: i32 = 42;
const READY_TIMEOUT: Duration = Duration::from_secs(40);

#[derive(Clone)]
struct Layout {
    base: PathBuf,
    data: PathBuf,
    edition: &'static str,
    exe: PathBuf,
}

struct Ready {
    url: String,
    port: u16,
    token: String,
}

/// 正在运行的内核
struct CoreProc {
    child: Child,
    port: u16,
    token: String,
}

struct CoreHolder(Arc<Mutex<Option<CoreProc>>>);

fn main() {
    let started = Instant::now();
    let lay = match layout() {
        Some(l) => l,
        None => {
            fatal("找不到 current.json，程序目录不完整，请重新下载。");
            return;
        }
    };
    let _ = fs::create_dir_all(lay.data.join("logs"));
    log(&lay, &format!("外壳启动 edition={} base={}", lay.edition, lay.base.display()));

    let force_browser = std::env::args().any(|a| a == "--browser") || std::env::var("WUSIM_BROWSER").is_ok();
    if force_browser || !webview_available() {
        log(&lay, "没有可用的 WebView，改用系统浏览器显示界面");
        browser_mode(&lay);
        return;
    }
    window_mode(lay, started);
}

/// 有窗口的正常模式
fn window_mode(lay: Layout, started: Instant) {
    let holder = Arc::new(Mutex::new(None::<CoreProc>));
    let holder_for_setup = holder.clone();
    let lay_for_setup = lay.clone();

    tauri::Builder::default()
        .manage(CoreHolder(holder))
        .setup(move |app| {
            let win = app.get_webview_window("main").expect("main window");
            let handle = app.handle().clone();
            let holder = holder_for_setup.clone();
            let lay = lay_for_setup.clone();
            thread::spawn(move || {
                let (child, ready) = match launch_with_rollback(&lay, "tauri", false) {
                    Ok(v) => v,
                    Err(e) => {
                        log(&lay, &format!("内核启动失败：{e}"));
                        let msg = serde_json::to_string(&e).unwrap_or_default();
                        let _ = win.eval(&format!("window.showError && window.showError({msg})"));
                        return;
                    }
                };
                log(&lay, &format!("内核就绪，外壳启动到现在 {} ms", started.elapsed().as_millis()));
                let url = ready.url.clone();
                *holder.lock().unwrap() = Some(CoreProc { child, port: ready.port, token: ready.token });
                match tauri::Url::parse(&format!("{url}&shell=tauri")) {
                    Ok(u) => {
                        let _ = win.navigate(u);
                    }
                    Err(e) => log(&lay, &format!("地址不对：{e}")),
                }
                // 盯着内核：退出码 42 就重启外壳，其他情况关窗口
                loop {
                    thread::sleep(Duration::from_millis(300));
                    let mut guard = holder.lock().unwrap();
                    let Some(c) = guard.as_mut() else { return };
                    if let Ok(Some(status)) = c.child.try_wait() {
                        guard.take();
                        drop(guard);
                        let code = status.code().unwrap_or(-1);
                        log(&lay, &format!("内核退出，退出码 {code}"));
                        if code == EXIT_RESTART {
                            restart_self(&lay);
                        }
                        handle.exit(0);
                        return;
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                let state = window.state::<CoreHolder>();
                let core = state.0.lock().unwrap().take();
                if let Some(c) = core {
                    stop_core(c);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("启动窗口失败");
}

/// 没有 WebView：内核自己打开系统浏览器，外壳等它退出
fn browser_mode(lay: &Layout) {
    match launch_with_rollback(lay, "browser", true) {
        Ok((mut child, _)) => {
            let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
            log(lay, &format!("内核退出，退出码 {code}"));
            if code == EXIT_RESTART {
                restart_self(lay);
            }
        }
        Err(e) => {
            log(lay, &format!("内核启动失败：{e}"));
            fatal(&format!("Wusim 启动失败：{e}"));
        }
    }
}

fn webview_available() -> bool {
    tauri::webview_version().is_ok()
}

/// 找程序目录：免安装版和 Windows 安装版是 exe 所在目录；deb / AppImage 是 ../lib/Wusim；
/// macOS 安装版（dmg 里的 .app）是 ../Resources
fn layout() -> Option<Layout> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let candidates = [
        dir.clone(),
        dir.join("../lib/Wusim"),
        dir.join("../lib/wusim"),
        dir.join("../Resources"),
    ];
    let base = candidates.into_iter().find(|p| p.join("current.json").is_file())?;
    let base = plain_path(base.canonicalize().unwrap_or(base));
    let appimage = std::env::var_os("APPIMAGE").is_some();
    let portable = !appimage && (base.join("portable").is_file() || dir.join("portable").is_file());
    let edition = if appimage {
        "appimage"
    } else if portable {
        "portable"
    } else {
        "installer"
    };
    let mut data = if portable { base.join("data") } else { user_data_dir() };
    if portable && fs::create_dir_all(&data).is_err() {
        // 解压到了只读目录：数据退回用户目录
        data = user_data_dir();
    }
    Some(Layout { base, data, edition, exe })
}

/// Windows 上 canonicalize 会变成 \\?\D:\... 这种写法，Java 认不了，去掉前缀
fn plain_path(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy().to_string();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => p,
    }
}

fn user_data_dir() -> PathBuf {
    if cfg!(windows) {
        if let Some(a) = std::env::var_os("APPDATA") {
            return PathBuf::from(a).join("Wusim");
        }
    }
    if cfg!(target_os = "macos") {
        if let Some(h) = std::env::var_os("HOME") {
            return PathBuf::from(h).join("Library/Application Support/Wusim");
        }
    }
    if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(x).join("wusim");
    }
    if let Some(h) = std::env::var_os("HOME") {
        return PathBuf::from(h).join(".local/share/wusim");
    }
    std::env::temp_dir().join("wusim")
}

fn read_current(base: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(base.join("current.json")).map_err(|e| format!("读取 current.json 失败：{e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("current.json 格式不对：{e}"))
}

/// 启动内核；起不来而且有上一个版本，就回滚再试一次
fn launch_with_rollback(lay: &Layout, shell: &str, open_browser: bool) -> Result<(Child, Ready), String> {
    match launch(lay, shell, open_browser) {
        Ok(v) => Ok(v),
        Err(first) => {
            let cur = read_current(&lay.base)?;
            let Some(prev) = cur.get("previous").filter(|p| p.is_object()) else {
                return Err(first);
            };
            log(lay, &format!("新版本起不来（{first}），回滚到 {prev}"));
            let text = serde_json::to_string_pretty(prev).unwrap_or_default();
            fs::write(lay.base.join("current.json"), text).map_err(|e| format!("回滚失败：{e}"))?;
            launch(lay, shell, open_browser).map_err(|e| format!("{first}；回滚后仍然失败：{e}"))
        }
    }
}

fn launch(lay: &Layout, shell: &str, open_browser: bool) -> Result<(Child, Ready), String> {
    let cur = read_current(&lay.base)?;
    let app_ver = cur["app"].as_str().ok_or("current.json 缺少 app")?;
    let rt_ver = cur["runtime"].as_str().ok_or("current.json 缺少 runtime")?;
    let app_dir = lay.base.join("app").join(app_ver);
    let java = lay
        .base
        .join("runtime")
        .join(rt_ver)
        .join("bin")
        .join(if cfg!(windows) { "java.exe" } else { "java" });
    if !java.is_file() {
        return Err(format!("找不到 Java 运行时：{}", java.display()));
    }

    let mut cmd = Command::new(&java);
    cmd.arg("-Xms32m").arg("-Xmx1g").arg("-XX:+UseSerialGC").arg("-Xshare:auto");
    // AppCDS：第一次正常退出时在数据目录生成类数据归档，之后启动更快。归档和 jar 路径绑定，所以不随安装包发
    let cds = lay.data.join("cds");
    if fs::create_dir_all(&cds).is_ok() {
        cmd.arg("-XX:+AutoCreateSharedArchive")
            .arg(format!("-XX:SharedArchiveFile={}", cds.join(format!("core-{app_ver}-{rt_ver}.jsa")).display()));
    }
    cmd.arg("-Dfile.encoding=UTF-8")
        .arg("-jar")
        .arg(app_dir.join("wusim-core.jar"))
        .arg("--base-dir")
        .arg(&lay.base)
        .arg("--data-dir")
        .arg(&lay.data)
        .arg("--web-dir")
        .arg(app_dir.join("web"))
        .arg("--edition")
        .arg(lay.edition)
        .arg("--shell")
        .arg(shell);
    if open_browser {
        cmd.arg("--open-browser");
    }
    if let Ok(u) = std::env::var("WUSIM_UPDATE_URL") {
        cmd.arg("--update-url").arg(u);
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|e| format!("启动 Java 失败：{e}"))?;
    let stdout = child.stdout.take().ok_or("拿不到内核输出")?;
    let stderr = child.stderr.take();
    let (tx, rx) = mpsc::channel::<String>();
    let log_path = lay.data.join("logs").join("shell.log");
    thread::spawn(move || {
        let mut sent = false;
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if !sent && line.starts_with(READY_PREFIX) {
                let _ = tx.send(line[READY_PREFIX.len()..].to_string());
                sent = true;
            }
        }
    });
    if let Some(err) = stderr {
        thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                append(&log_path, &format!("[core stderr] {line}"));
            }
        });
    }

    let deadline = Instant::now() + READY_TIMEOUT;
    loop {
        if let Ok(json) = rx.recv_timeout(Duration::from_millis(200)) {
            let v: Value = serde_json::from_str(&json).map_err(|e| format!("就绪信息格式不对：{e}"))?;
            let url = v["url"].as_str().ok_or("就绪信息里没有地址")?.to_string();
            let port = v["port"].as_u64().unwrap_or(0) as u16;
            let token = v["token"].as_str().unwrap_or_default().to_string();
            return Ok((child, Ready { url, port, token }));
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!("内核还没就绪就退出了，退出码 {:?}", status.code()));
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            return Err("内核 40 秒内没有就绪".into());
        }
    }
}

/// 关窗口时先请内核正常退出（这样 AppCDS 归档才会写出来），3 秒没退再强制结束
fn stop_core(mut c: CoreProc) {
    use std::net::TcpStream;
    if let Ok(mut s) = TcpStream::connect(("127.0.0.1", c.port)) {
        let req = format!(
            "POST /api/shutdown HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nX-Wusim-Token: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            c.port, c.token
        );
        let _ = s.write_all(req.as_bytes());
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if let Ok(Some(_)) = c.child.try_wait() {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let _ = c.child.kill();
}

/// 重新启动外壳。用启动时的 exe 路径：自动更新把旧 exe 改了名，同一路径上已经是新版本
fn restart_self(lay: &Layout) {
    log(lay, "重启外壳");
    let mut cmd = Command::new(&lay.exe);
    if std::env::args().any(|a| a == "--browser") {
        cmd.arg("--browser");
    }
    if let Err(e) = cmd.spawn() {
        log(lay, &format!("重启失败：{e}"));
    }
}

fn log(lay: &Layout, msg: &str) {
    append(&lay.data.join("logs").join("shell.log"), msg);
}

fn append(path: &Path, msg: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let _ = writeln!(f, "{now} {msg}");
    }
}

/// 启动前就失败时的提示（这时候还没有窗口）
fn fatal(msg: &str) {
    #[cfg(windows)]
    {
        let text: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "Wusim".encode_utf16().chain(std::iter::once(0)).collect();
        extern "system" {
            fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, utype: u32) -> i32;
        }
        unsafe {
            MessageBoxW(0, text.as_ptr(), title.as_ptr(), 0x10);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("{msg}");
    }
}
