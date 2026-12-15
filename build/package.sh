#!/usr/bin/env bash
# Wusim 打包脚本（Windows 用 Git Bash，Linux / macOS 直接跑）。
#
#   build/package.sh core              构建内核和前端，生成精简 JRE，组装 build/out/pkg（安装包和免安装版共用的目录）
#   build/package.sh portable 外壳文件  组装免安装版压缩包和自动更新用的组件包，放到 build/out/dist
#
# 需要：JAVA_HOME 指向 JDK 21（带 jmods）、Maven、Node 22。
# 可选环境变量：WUSIM_VERSION（默认取 core/pom.xml 的 revision）、MVN_ARGS（比如 -s 设置文件）、SKIP_WEB=1（前端已构建）
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
OUT="$ROOT/build/out"
PKG="$OUT/pkg"
DIST="$OUT/dist"
: "${JAVA_HOME:?需要 JAVA_HOME 指向 JDK 21}"

VERSION=${WUSIM_VERSION:-$(sed -n 's:.*<revision>\(.*\)</revision>.*:\1:p' "$ROOT/core/pom.xml" | head -1)}
case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*) OS=windows; EXE=.exe ;;
  Darwin) OS=macos; EXE= ;;
  *) OS=linux; EXE= ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) ARCH=x86_64 ;;
  aarch64 | arm64) ARCH=aarch64 ;;
  *) ARCH=$(uname -m) ;;
esac
PLATFORM="$OS-$ARCH"
JAVA="$JAVA_HOME/bin/java$EXE"
JRE_VERSION=$("$JAVA" -XshowSettings:properties -version 2>&1 | sed -n 's/^ *java.version = \([0-9.]*\).*/\1/p' | head -1)
# 内核用到的 JDK 模块：java.net.http（检查更新）、jdk.crypto.ec（Ed25519 验签）、jdk.unsupported（Netty）、
# java.desktop（以后 1078 推流画面和拍照要用 AWT）、jdk.charsets（GBK/GB2312，协议库报文解析要 Charset.forName）。
# 打包后会用这个 JRE 跑一遍内核自检，缺模块会直接失败
MODULES=java.base,java.desktop,java.logging,java.net.http,jdk.charsets,jdk.crypto.ec,jdk.unsupported

zipdir() { # zipdir 目录 输出文件
  rm -f "$2"
  if [ "$OS" = macos ]; then
    # macOS 用系统 zip：jar 打包会丢掉执行位，.app 里的二进制和 JRE/bin/java 解压后起不来
    (cd "$1" && zip -q -r "$2" .)
  else
    (cd "$1" && "$JAVA_HOME/bin/jar$EXE" --create --no-manifest --file "$2" .)
  fi
}

size() { du -sh "$1" | cut -f1; }

build_core() {
  echo "== Wusim $VERSION · $PLATFORM · JDK $JRE_VERSION"
  rm -rf "$PKG"
  mkdir -p "$PKG/app/$VERSION" "$PKG/runtime" "$DIST"

  echo "== 构建内核"
  (cd "$ROOT/core" && mvn -B -q ${MVN_ARGS:-} -Drevision="$VERSION" package)
  cp "$ROOT/core/wusim-core/target/wusim-core.jar" "$PKG/app/$VERSION/"

  if [ -z "${SKIP_WEB:-}" ]; then
    echo "== 构建前端"
    (cd "$ROOT/app" && npm ci --no-audit --no-fund && npm run build)
  fi
  cp -r "$ROOT/app/dist" "$PKG/app/$VERSION/web"

  echo "== 生成精简 JRE（${MODULES}）"
  "$JAVA_HOME/bin/jlink$EXE" --add-modules "$MODULES" --strip-debug --no-man-pages --no-header-files \
    --compress zip-6 --generate-cds-archive --output "$PKG/runtime/$JRE_VERSION"

  cat > "$PKG/current.json" <<EOF
{
  "app": "$VERSION",
  "runtime": "$JRE_VERSION",
  "shell": "$VERSION"
}
EOF

  echo "== 用精简 JRE 跑内核自检"
  rm -rf "$OUT/selftest"
  "$PKG/runtime/$JRE_VERSION/bin/java$EXE" -jar "$PKG/app/$VERSION/wusim-core.jar" --self-test \
    --data-dir "$OUT/selftest" --web-dir "$PKG/app/$VERSION/web"

  echo "== 组件包（自动更新用）"
  zipdir "$PKG/app/$VERSION" "$DIST/wusim-app-$VERSION.zip"
  zipdir "$PKG/runtime/$JRE_VERSION" "$DIST/wusim-runtime-$JRE_VERSION-$PLATFORM.zip"

  echo "== 体积"
  echo "内核 jar   $(size "$PKG/app/$VERSION/wusim-core.jar")"
  echo "前端       $(size "$PKG/app/$VERSION/web")"
  echo "精简 JRE   $(size "$PKG/runtime/$JRE_VERSION")"
  echo "pkg 合计   $(size "$PKG")"
  ls -la "$DIST"
}

build_portable() {
  local shell_bin=${1:?需要外壳路径（macOS 上传 tauri 生成的 .app 目录）}
  [ -d "$PKG" ] || { echo "先运行 build/package.sh core"; exit 1; }
  mkdir -p "$DIST"
  local name="Wusim"
  local exe_name="Wusim$EXE"
  [ "$OS" = linux ] && exe_name=wusim
  local dir="$OUT/portable/$name"
  rm -rf "$OUT/portable"
  mkdir -p "$dir"

  if [ "$OS" = macos ]; then
    # macOS 必须整个 .app 一起发：裸二进制没有 Info.plist，WKWebView 起不来。
    # app/runtime/current.json 放进 Contents/Resources，外壳从 exe 的 ../Resources 找到；
    # 加 portable 标记表示数据写在解压目录里。
    [ -d "$shell_bin" ] || { echo "macOS 要传 .app 目录：$shell_bin"; exit 1; }
    cp -r "$shell_bin" "$dir/Wusim.app"
    local res="$dir/Wusim.app/Contents/Resources"
    # tauri 已按 tauri.conf.json 的 resources 把 current.json/app/runtime 打进 .app，
    # 这里只校验（不能覆盖：JRE 的 legal/ 里有只读文件，cp 会 Permission denied）
    for f in current.json app runtime; do
      [ -e "$res/$f" ] || { echo ".app 里缺资源 $f，检查 tauri.conf.json 的 bundle.resources"; exit 1; }
    done
    : > "$res/portable"
    # macOS 不发布 shell 组件包：自动更新替换 .app 内的二进制会破坏资源结构，内核只更新 app/runtime
  else
    cp "$shell_bin" "$dir/$exe_name"
    chmod +x "$dir/$exe_name" || true
    : > "$dir/portable"
    cp "$PKG/current.json" "$dir/"
    cp -r "$PKG/app" "$PKG/runtime" "$dir/"

    mkdir -p "$OUT/shell"
    rm -rf "$OUT/shell"/*
    cp "$shell_bin" "$OUT/shell/$exe_name"
    zipdir "$OUT/shell" "$DIST/wusim-shell-$VERSION-$PLATFORM.zip"
  fi

  zipdir "$OUT/portable" "$DIST/Wusim-$VERSION-$PLATFORM-portable.zip"
  echo "外壳       $(size "$shell_bin")"
  echo "免安装目录 $(size "$dir")"
  ls -la "$DIST"
}

case "${1:-}" in
  core) build_core ;;
  portable) build_portable "${2:-}" ;;
  *) echo "用法：build/package.sh core | portable 外壳文件"; exit 1 ;;
esac
