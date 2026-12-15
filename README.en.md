<p align="center">
  <img src="docs/logo.svg" width="96" alt="Wusim">
</p>

<h1 align="center">Wusim</h1>

<p align="center">
  An open-source, cross-platform vehicle device simulator. No hardware needed — talk to your platform with real protocols, and debug, test and load-test from one window.
</p>

<p align="center">
  <a href="https://github.com/xiaowu-iot/wusim/actions/workflows/ci.yml"><img src="https://github.com/xiaowu-iot/wusim/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/xiaowu-iot/wusim/releases/latest"><img src="https://img.shields.io/github/v/release/xiaowu-iot/wusim?color=0B6E57" alt="Release"></a>
  <a href="https://github.com/xiaowu-iot/wusim/releases"><img src="https://img.shields.io/github/downloads/xiaowu-iot/wusim/total?color=0B6E57" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-0B6E57" alt="Platform">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/xiaowu-iot/wusim?color=0B6E57" alt="License"></a>
  <a href="#contact"><img src="https://img.shields.io/badge/QQ-177183719-12B7F5?logo=tencentqq&logoColor=white" alt="QQ 177183719"></a>
</p>

<p align="center">
  <a href="https://wusim.xiaowuiot.com">Website</a> ·
  <a href="https://wusim.xiaowuiot.com/guide-en.html">User guide</a> ·
  <a href="https://github.com/xiaowu-iot/wusim/releases/latest">Download</a> ·
  <a href="https://github.com/xiaowu-iot/wusim/issues">Issues</a>
  <br>
  <a href="README.md">简体中文</a> | English
</p>

<p align="center">
  <img src="docs/images/workbench-en.png" alt="Packet workbench" width="900">
</p>

## About

Anyone building or testing a telematics platform (fleet monitoring, logistics, sanitation, construction vehicles…) runs into the same question: where do the devices come from? Real terminals are few and hard to move around, scenarios are hard to reproduce, hand-crafted packets need headers, escaping and checksums, and load tests need thousands of devices online at once.

Wusim puts all of that into one desktop app: pick a message and get the packet, paste a packet and get it parsed; debug one device at a time or bring thousands online, driving real roads, raising alarms on cue and answering platform commands like real terminals.

## Features

- **Packet workbench**: forms for every terminal-side JT/T 808 message (2011 / 2013 / 2019); header, length, escaping and checksum recomputed as you type; bit grids for alarm and status flags, editable lists for location additional info; hex colored by field with two-way byte ↔ field highlighting.
- **Value modes**: any field can be fixed, a variable (`${phone}`, `${authCode}`, the device's current position…), a random range or an increment; each device gets its own values when sending to many.
- **Paste and parse**: frames split automatically, field tree, problems in red (bad checksum, wrong length, broken escaping); send as is, fixed, or as the target devices; fill the form back; compare two frames byte by byte.
- **Devices in bulk**: generate by rule (phone numbers and plates counting up, mixed protocol versions, logins per second), CSV import / export; every step of connect → register → authenticate → online and every failure reason at a glance; auth codes saved automatically.
- **Scenarios**: driving on real Shenzhen roads; active-safety alarms with attachment upload; 10 faults such as blind-area backfill, speeding, fatigue, emergency alarm, auth failure, position drift and bad frames, with adjustable pace; scheduled tasks that send favorite packets at an interval.
- **Auto replies**: platform commands (parameters, queries, photos, upgrades, JT/T 1078 audio/video, attachment upload) are answered like a real terminal, or per command with a failure, no reply, a delay, a custom packet or a disconnect — for testing the platform's error handling.
- **Log and statistics**: live traffic table (only visible rows are drawn, thousands stay smooth), filters, export; message counts, platform and terminal response times; daily log files.
- **GB/T 32960**: EV login and realtime data (vehicle, motors, position, cell voltage extremes, alarms), with SOC following driving and charging.
- **GB/T 28181**: simulated cameras / recorders — digest registration, keepalive, catalog, device info and status, mobile position subscriptions, live PS/RTP streaming (UDP / TCP, built-in test pattern, no ffmpeg needed), PTZ decoding, and 8 faults for testing platform robustness; SIP templates and parsing in the workbench.
- **A proper desktop app**: installer and portable editions, built-in updates (signature-verified, automatic rollback), Simplified Chinese / English, light / dark; falls back to the browser when WebView2 is missing.

## Screenshots

| Devices | Traffic log |
|---|---|
| <img src="docs/images/devices-en.png" alt="Devices"> | <img src="docs/images/logs-en.png" alt="Traffic log"> |
| **Scenarios** | **Packet workbench** |
| <img src="docs/images/scenarios-en.png" alt="Scenarios"> | <img src="docs/images/workbench-en.png" alt="Packet workbench"> |

## Download

Get the file for your system from [Releases](https://github.com/xiaowu-iot/wusim/releases/latest):

| System | Recommended | Portable |
|---|---|---|
| Windows 10 / 11 (x64) | `Wusim-version-windows-x86_64-setup.exe` | `Wusim-version-windows-x86_64-portable.zip` |
| Linux (x86_64) | `Wusim-version-linux-amd64.deb` | `Wusim-version-linux-x86_64.AppImage` |
| macOS (Apple silicon) | `Wusim-version-macos-aarch64.dmg` | `Wusim-version-macos-aarch64-portable.zip` |

- The installer installs for the current user without administrator rights; the portable edition runs right after unzipping and keeps its data next to it — good for locked-down PCs and USB drives.
- The app is not code-signed yet. If Windows SmartScreen warns on first run, click "More info → Run anyway"; on macOS, right-click and choose "Open" if Gatekeeper says the developer cannot be verified.
- Intel Macs and Linux ARM64 are not supported yet.

## Quick start

1. Open Wusim, go to Devices and click "Edit" to point the connection at your platform's host and port.
   No platform at hand? Start the built-in one: `wusim-core platform --port 7808` (accepts every registration).
2. Click "Create in bulk", enter a count and the first phone number, tick "Go online right away".
3. Green means online: send a 0x0200 from the Packets page and watch the platform's reply in the Log, or turn on speeding or backfill for a few vehicles on the Scenarios page.

See the [user guide](https://wusim.xiaowuiot.com/guide-en.html) for details.

## Protocols

| Protocol | Scope | Status |
|---|---|---|
| JT/T 808 | 2011 / 2013 / 2019: terminal-side messages, parsing, auto replies | ✅ |
| Active safety (Jiangsu standard) | ADAS / DSM alarms (0x64 / 0x65), 0x9208 attachment upload | ✅ |
| JT/T 1078 | Audio/video signaling, live and playback streaming (H.264) | ✅ |
| GB/T 32960 | EV login, realtime data, heartbeat | ✅ |
| GB/T 28181 | Video devices (IPC / NVR): registration, keepalive, catalog, mobile position, live streaming, PTZ (2016 / 2022) | ✅ |
| GB/T 19056 | Driving recorder (via JT/T 808 pass-through) | v0.3 |
| HJ 1239 | Heavy-duty diesel remote emission monitoring | v0.3 |
| JT/T 809 | Subordinate platform simulation | v0.4 |

Encoding and decoding come from the open-source [iot-protocols](https://github.com/xiaowu-iot/iot-protocols) library — the same implementation the platform side uses.

## Build from source

You need JDK 21, Maven 3.9+ and Node.js 22; building the desktop shell also needs Rust and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
# Install the protocol library locally first
git clone https://github.com/xiaowu-iot/iot-protocols.git
mvn -f iot-protocols/pom.xml install -DskipTests

# Core (with all tests) and UI
cd core && mvn package                  # core/wusim-core/target/wusim-core.jar
cd ../app && npm ci && npm run build    # app/dist

# Run in browser mode (no Rust needed)
java -jar core/wusim-core/target/wusim-core.jar --web-dir app/dist --open-browser

# Full installer and portable builds (same as CI)
bash build/package.sh core
cd app && npx tauri build
```

Headless bulk simulation for load tests and CI: `java -jar wusim-core.jar sim --help`, see [core/wusim-engine](core/wusim-engine/README.en.md).

### Project layout

```
wusim/
├── app/                 Desktop: Vue 3 + TypeScript UI; src-tauri/ is the Tauri 2 shell (Rust)
├── core/                Java 21 core (Maven multi-module)
│   ├── wusim-engine/    Simulation engine: JT/T 808 terminal, road driving, faults, active safety, 1078, 32960, 28181
│   ├── wusim-schema/    Message form definitions, form values ↔ packets
│   └── wusim-core/      Local HTTP / WebSocket API, devices, log, reply rules, updates, command line
├── build/               Packaging, version and smoke-test scripts
├── docs/                Website and user guide (GitHub Pages)
└── .github/workflows/   CI and release
```

Architecture: the Tauri shell starts the Java core (trimmed JRE; it listens only on a random 127.0.0.1 port and requires a token) and the window loads the UI served by the core. The core uses the protocol library for encoding; simulated devices are clients only, so nothing listens on external ports.

## Roadmap

- [x] v0.1: packet workbench, devices in bulk, scenarios and scheduled tasks, auto replies, log statistics, GB/T 32960, installer / portable editions with updates
- [x] v0.2: GB/T 28181 video device simulation (registration, keepalive, catalog, mobile position, live streaming, PTZ, faults)
- [ ] v0.3: GB/T 19056, HJ 1239; draw tracks on a map, import GPX / KML; scenario timeline; JT/T 1078 from local video files; Intel Macs and Linux ARM64
- [ ] v0.4: JT/T 809 subordinate platform; "simulated platform" mode for terminal makers; command-line runs from project files

## Contributing

[Issues](https://github.com/xiaowu-iot/wusim/issues) and pull requests are welcome — please read [CONTRIBUTING.md](CONTRIBUTING.md) first. English names for protocol fields and new languages are valuable contributions too.

## Acknowledgements

[iot-protocols](https://github.com/xiaowu-iot/iot-protocols) · [Tauri](https://tauri.app) · [Vue](https://vuejs.org) · [vue-i18n](https://vue-i18n.intlify.dev) · [Netty](https://netty.io) · [Jackson](https://github.com/FasterXML/jackson)

## Support

If wusim helps you, please give it a ⭐ Star or share it with others working on vehicle platforms. That means a lot.

Questions and ideas are always welcome in Issues.

If you'd like to, you can also buy the author a coffee. Every bit goes into keeping the project maintained. Thank you!

<p>
  <img src="docs/images/sponsor-card-wechat-en.png" alt="WeChat Pay" width="240">
  &emsp;&emsp;&emsp;&emsp;&emsp;
  <img src="docs/images/sponsor-card-alipay-en.png" alt="Alipay" width="240">
</p>

Please make sure the payee shows as "小物学长". Only the QR codes in this official repository are valid.

Names are shown as they appear in the payment record (masked). If you'd like a different name or a link to your GitHub profile, open an issue or message me on QQ (177183719).

### Thanks

| Name | Date |
|---|---|
| 🦊\*u | 2026-12 |

[See the full list](https://github.com/xiaowu-iot/.github/blob/main/SPONSORS.md)

## License

[Apache License 2.0](LICENSE) © 小物学长

## Contact

Author: 小物学长

- **QQ**: 177183719
- **Email**: 177183719@qq.com
- Questions and feature requests are welcome as [issues](https://github.com/xiaowu-iot/wusim/issues)

---

<p align="center">by 小物学长</p>
