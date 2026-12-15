#!/usr/bin/env bash
# 端到端冒烟（打包后跑，用的是精简 JRE）：起简易 808 平台和内核 → 建一台设备并上线 → 发一条位置 → 平台回 0x8001
#   build/smoke.sh                 默认用 build/out/pkg 里的 JRE 和内核
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
PKG="$ROOT/build/out/pkg"
APP=$(sed -n 's/.*"app": *"\([^"]*\)".*/\1/p' "$PKG/current.json")
RT=$(sed -n 's/.*"runtime": *"\([^"]*\)".*/\1/p' "$PKG/current.json")
case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) EXE=.exe ;; *) EXE= ;; esac
JAVA="$PKG/runtime/$RT/bin/java$EXE"
JAR="$PKG/app/$APP/wusim-core.jar"
WORK="$ROOT/build/out/smoke"
rm -rf "$WORK" && mkdir -p "$WORK"
PLATFORM_PORT=27808
CORE_PORT=28990
TOKEN=smoke

"$JAVA" -jar "$JAR" platform --port $PLATFORM_PORT --quiet > "$WORK/platform.log" 2>&1 &
PLATFORM_PID=$!
"$JAVA" -jar "$JAR" --listen 127.0.0.1:$CORE_PORT --token $TOKEN --data-dir "$WORK/data" --web-dir "$PKG/app/$APP/web" \
  > "$WORK/core.log" 2>&1 &
CORE_PID=$!
cleanup() { kill $CORE_PID $PLATFORM_PID 2>/dev/null || true; }
trap cleanup EXIT

api() { # api 方法 路径 [JSON]
  if [ $# -ge 3 ]; then
    curl -s -X "$1" -H "X-Wusim-Token: $TOKEN" -H 'Content-Type: application/json' --data "$3" "http://127.0.0.1:$CORE_PORT/api$2"
  else
    curl -s -H "X-Wusim-Token: $TOKEN" "http://127.0.0.1:$CORE_PORT/api$2"
  fi
}
wait_for() { # wait_for 秒数 说明 命令...
  local secs=$1 what=$2; shift 2
  for _ in $(seq 1 $((secs * 5))); do
    if "$@" > /dev/null 2>&1; then echo "✓ $what"; return 0; fi
    sleep 0.2
  done
  echo "✗ ${what}（等了 ${secs} 秒）"; echo '--- core.log'; cat "$WORK/core.log"; echo '--- platform.log'; cat "$WORK/platform.log"; exit 1
}

wait_for 30 "内核就绪" grep -q WUSIM_READY "$WORK/core.log"
wait_for 30 "平台就绪" grep -q '808 平台已启动' "$WORK/platform.log"
api POST /connection "{\"host\":\"127.0.0.1\",\"port\":$PLATFORM_PORT,\"reportInterval\":60}" > /dev/null
api POST /devices/create '{"phone":"13800000001","plate":"粤B00001","version":"2019","online":true}' > /dev/null
wait_for 30 "设备注册、鉴权、上线" sh -c "curl -s -H 'X-Wusim-Token: $TOKEN' http://127.0.0.1:$CORE_PORT/api/devices | grep -q '\"status\":\"online\"'"
api POST /wb/sendForm '{"id":"0x0200","follow":true,"phones":["13800000001"],"head":{"version":"2019","serial":4321},"values":{"lat":22.5,"lng":114.05,"speed":66.6,"status":3,"alarm":0,"time":""}}' > "$WORK/send.json"
grep -q '"devices":1' "$WORK/send.json" || { echo "✗ 发送失败：$(cat "$WORK/send.json")"; exit 1; }
# 平台对流水号 4321（0x10E1）的位置回 0x8001
wait_for 15 "平台应答 0x8001" sh -c "curl -s -H 'X-Wusim-Token: $TOKEN' 'http://127.0.0.1:$CORE_PORT/api/logs?q=0x8001' | grep -q '\"replySerial\":4321'"
api POST /devices/offline '{"phones":[]}' > /dev/null
echo "冒烟通过"
