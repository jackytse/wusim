<p align="center">
  <img src="docs/logo.svg" width="96" alt="Wusim">
</p>

<h1 align="center">Wusim</h1>

<p align="center">
  开源、跨平台的车辆设备模拟器：不用真机，用真实协议连平台，调试、测试、压测都在一个窗口里。
</p>

<p align="center">
  <a href="https://github.com/xiaowu-iot/wusim/actions/workflows/ci.yml"><img src="https://github.com/xiaowu-iot/wusim/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/xiaowu-iot/wusim/releases/latest"><img src="https://img.shields.io/github/v/release/xiaowu-iot/wusim?color=0B6E57" alt="Release"></a>
  <a href="https://github.com/xiaowu-iot/wusim/releases"><img src="https://img.shields.io/github/downloads/xiaowu-iot/wusim/total?color=0B6E57" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-0B6E57" alt="Platform">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/xiaowu-iot/wusim?color=0B6E57" alt="License"></a>
  <a href="#联系作者"><img src="https://img.shields.io/badge/QQ-177183719-12B7F5?logo=tencentqq&logoColor=white" alt="QQ 177183719"></a>
</p>

<p align="center">
  <a href="https://wusim.xiaowuiot.com">官网</a> ·
  <a href="https://wusim.xiaowuiot.com/guide.html">使用文档</a> ·
  <a href="https://github.com/xiaowu-iot/wusim/releases/latest">下载</a> ·
  <a href="https://github.com/xiaowu-iot/wusim/issues">问题反馈</a>
  <br>
  简体中文 | <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="docs/images/workbench.png" alt="报文工作台" width="900">
</p>

## 简介

对接车载终端的平台（车辆监控、物流、环卫、渣土、两客一危……）开发和测试时，总绕不开「设备从哪来」：真机少、搬不动、场景难复现；手搓报文要算消息头、转义、校验；压测要几千台同时在线。

Wusim 把这些装进一个桌面程序：选一条消息就出报文，粘贴一段报文就能解析；一台一台调试，也能一次上线上千台，让它们沿真实道路行驶、按场景报警、像真终端一样应答平台的指令。

## 功能特性

- **报文工作台**：JT/T 808（2011 / 2013 / 2019）终端侧消息都有表单，改参数实时重算消息头、长度、转义、校验；报警和状态位用位开关网格，位置附加信息是可增删的列表；十六进制按字段着色，字节和字段双向高亮。
- **取值方式**：任一字段可设成固定、变量（`${phone}`、`${authCode}`、设备当前位置……）、随机范围、自增；发给多台设备时每台各自代入。
- **粘贴解析**：自动切帧、出字段树、问题标红（校验错、长度不对、转义不完整）；原样发送 / 修正后发送 / 换成目标设备发送；回填表单再改；两帧逐字节对比。
- **设备和批量**：按规则批量生成（终端号、车牌递增，协议版本混合，每秒上线数），CSV 导入导出；连接 → 注册 → 鉴权 → 在线每一步和失败原因一目了然；鉴权码自动保存。
- **场景**：沿深圳真实道路行驶；主动安全报警和附件上传；盲区补传、超速、疲劳驾驶、紧急报警、鉴权失败、定位漂移、坏帧等 10 种故障场景，节奏可压缩；定时任务按间隔发收藏的报文。
- **自动应答**：平台下发的参数设置、查询、拍照、升级、1078 音视频、附件上传默认像真终端一样应答，也能逐条改成回失败、不回、延迟、自定义报文、断开连接，专测平台的异常处理。
- **日志和统计**：实时收发表（只画可见行，几千条不卡）、筛选、导出；各消息计数、平台和终端的应答耗时；按天写盘。
- **GB/T 32960**：新能源车登入、实时数据（整车、电机、位置、单体电压极值、报警）、SOC 随行驶和充电变化。
- **GB/T 28181**：模拟国标摄像机 / 录像机：注册（摘要认证）、心跳、目录、设备信息和状态、移动位置订阅、实时点播推 PS/RTP（UDP / TCP，内置测试画面，不用 ffmpeg）、云台指令解析，8 个异常开关专测平台容错；报文工作台有 SIP 模板和解析。
- **好用的桌面软件**：安装版和免安装版、软件内自动更新（签名校验、失败自动回滚）、简体中文 / English、浅色 / 深色；没有 WebView2 时自动改用浏览器打开。

## 截图

| 设备 | 收发日志 |
|---|---|
| <img src="docs/images/devices.png" alt="设备"> | <img src="docs/images/logs.png" alt="收发日志"> |
| **场景** | **报文工作台** |
| <img src="docs/images/scenarios.png" alt="场景"> | <img src="docs/images/workbench.png" alt="报文工作台"> |

## 下载安装

在 [Releases](https://github.com/xiaowu-iot/wusim/releases/latest) 下载对应系统的文件：

| 系统 | 推荐 | 免安装 |
|---|---|---|
| Windows 10 / 11（x64） | `Wusim-版本-windows-x86_64-setup.exe` | `Wusim-版本-windows-x86_64-portable.zip` |
| Linux（x86_64） | `Wusim-版本-linux-amd64.deb` | `Wusim-版本-linux-x86_64.AppImage` |
| macOS（Apple 芯片） | `Wusim-版本-macos-aarch64.dmg` | `Wusim-版本-macos-aarch64-portable.zip` |

- 安装版按当前用户安装，不需要管理员权限；免安装版解压即用，数据放在程序旁边，适合锁了权限的电脑和 U 盘。
- 程序暂未做代码签名，Windows 第一次运行如果提示「Windows 已保护你的电脑」，点「更多信息 → 仍要运行」；macOS 第一次打开如果提示无法验证开发者，用右键「打开」。
- Intel 芯片的 macOS 和 Linux ARM64 暂未支持。

## 快速开始

1. 打开 Wusim，进「设备」页，点「修改」把连接配置改成你的平台地址和端口。
   手边没有平台可以先用自带的：`wusim-core platform --port 7808`（终端注册即通过）。
2. 点「批量生成」，填数量和起始终端号，勾「建好后马上上线」。
3. 设备变绿就在线了：去「报文工作台」选 0x0200 发一条，在「日志」里看平台的应答；或者去「场景」给几台车开超速、补传。

详细用法见 [使用文档](https://wusim.xiaowuiot.com/guide.html)。

## 支持的协议

| 协议 | 说明 | 状态 |
|---|---|---|
| JT/T 808 | 2011 / 2013 / 2019，终端侧消息生成、解析、自动应答 | ✅ |
| 主动安全（苏标） | ADAS / DSM 报警（0x64 / 0x65），0x9208 附件上传 | ✅ |
| JT/T 1078 | 音视频信令、实时和回放推流（H.264） | ✅ |
| GB/T 32960 | 新能源车登入、实时数据、心跳 | ✅ |
| GB/T 28181 | 国标视频设备（IPC / NVR）：注册、心跳、目录、移动位置、点播推流、云台（2016 / 2022） | ✅ |
| GB/T 19056 | 行驶记录仪（经 808 透传） | v0.3 |
| HJ 1239 | 重型柴油车远程排放监控 | v0.3 |
| JT/T 809 | 下级平台模拟 | v0.4 |

编解码基于开源协议库 [iot-protocols](https://github.com/xiaowu-iot/iot-protocols)，和平台端用的是同一份实现。

## 从源码构建

需要 JDK 21、Maven 3.9+、Node.js 22；编译桌面外壳还需要 Rust 和 [Tauri 2 的系统依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
# 协议库先装到本地
git clone https://github.com/xiaowu-iot/iot-protocols.git
mvn -f iot-protocols/pom.xml install -DskipTests

# 内核（含全部测试）和界面
cd core && mvn package                  # core/wusim-core/target/wusim-core.jar
cd ../app && npm ci && npm run build    # app/dist

# 浏览器模式运行（不需要 Rust）
java -jar core/wusim-core/target/wusim-core.jar --web-dir app/dist --open-browser

# 打完整的安装包和免安装版（和 CI 一样）
bash build/package.sh core
cd app && npx tauri build
```

命令行批量模拟（不开界面，适合压测和 CI）：`java -jar wusim-core.jar sim --help`，见 [core/wusim-engine](core/wusim-engine/README.md)。

### 项目结构

```
wusim/
├── app/                 桌面端：Vue 3 + TypeScript 界面，src-tauri/ 是 Tauri 2 外壳（Rust）
├── core/                Java 21 内核（Maven 多模块）
│   ├── wusim-engine/    模拟引擎：808 终端状态机、沿路行驶、故障场景、主动安全、1078、32960、28181
│   ├── wusim-schema/    消息表单描述，表单值和报文互转
│   └── wusim-core/      本地 HTTP / WebSocket 接口、设备管理、日志、应答规则、自动更新、命令行入口
├── build/               打包、版本号、冒烟脚本
├── docs/                官网和使用文档（GitHub Pages）
└── .github/workflows/   CI 和发布
```

架构：Tauri 外壳拉起 Java 内核（精简 JRE，内核只监听 127.0.0.1 的随机端口并要求令牌），窗口直接加载内核提供的界面；内核依赖协议库做编解码，模拟设备都是客户端，不监听外网端口。

## 路线图

- [x] v0.1：报文工作台、设备和批量、场景和定时任务、自动应答、日志统计、32960、安装版 / 免安装版和自动更新
- [x] v0.2：GB/T 28181 国标视频设备模拟（注册、心跳、目录、移动位置、点播推流、云台、异常开关）
- [ ] v0.3：GB/T 19056、HJ 1239；地图上画轨迹、导入 GPX / KML；场景时间线；1078 推本地视频；Intel 芯片 macOS 和 Linux ARM64
- [ ] v0.4：JT/T 809 下级平台模拟；「模拟平台」模式（给终端厂商测设备）；命令行读工程文件跑场景

## 参与贡献

欢迎提 [Issue](https://github.com/xiaowu-iot/wusim/issues) 反馈问题和需求，也欢迎 PR，提交前请看 [CONTRIBUTING.md](CONTRIBUTING.md)。补充协议字段的英文名、增加新语言同样是很有价值的贡献。

## 致谢

[iot-protocols](https://github.com/xiaowu-iot/iot-protocols) · [Tauri](https://tauri.app) · [Vue](https://vuejs.org) · [vue-i18n](https://vue-i18n.intlify.dev) · [Netty](https://netty.io) · [Jackson](https://github.com/FasterXML/jackson)

## 支持项目

如果 wusim 对你有帮助，欢迎点个 ⭐ Star，或者推荐给身边做车辆平台、调试终端的朋友，这是对项目最大的支持。

遇到问题、有好的想法，欢迎提 Issue，每条都会看。

如果你愿意，也可以请作者喝杯咖啡，所有支持都会用在项目的持续维护上。谢谢！

<p>
  <img src="docs/images/sponsor-card-wechat.png" alt="微信支付" width="240">
  &emsp;&emsp;&emsp;&emsp;&emsp;
  <img src="docs/images/sponsor-card-alipay.png" alt="支付宝" width="240">
</p>

付款时请核对收款方为「小物学长」，收款码以本仓库（GitHub xiaowu-iot/wusim、Gitee 官方仓库）为准，其他地方的复制品与本项目无关。

名单按付款记录显示的昵称列出（已打码）；想换成别的昵称或附上 GitHub 主页，可以提个 Issue、加 QQ 177183719，或在公众号私信告诉我。

### 致谢

| 昵称 | 时间 |
|---|---|
| 🦊\*u | 2026-12 |

[查看全部致谢名单](https://github.com/xiaowu-iot/.github/blob/main/SPONSORS.md)

## 许可证

[Apache License 2.0](LICENSE) © 小物学长

## 联系作者

作者：小物学长

- **QQ**：177183719
- **邮箱**：177183719@qq.com
- 使用问题、功能建议欢迎提 [Issue](https://github.com/xiaowu-iot/wusim/issues)；设备接入、协议对接的系统讲解见[学习站](https://learn.xiaowuiot.com)

---

<p align="center">小物学长出品</p>
