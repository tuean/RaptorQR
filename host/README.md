# RaptorQR Host Receiver (Rust + gpui / iced)

屏幕捕获版 RaptorQR 接收端:不再用摄像头,直接从屏幕指定区域读取动画 QR
码流,解码 RaptorQR 传输协议:文件重建到 `~/Downloads`,文本直接进剪贴板。

配合 `apps/web` 的发送端(或单文件 HTML 发送端)使用。典型场景:虚拟机
(隔离内网)里的文件 → 屏幕动画 QR → 宿主机捕获还原。

macOS/Linux 用 gpui 窗口;Windows 用 **iced**(纯 CPU 光栅,不需要 GPU),
见下面的「Windows 接收端」。

## 构建与运行

```bash
cd host
cargo run --release
```

首次运行会要求 **屏幕录制权限**(macOS: 系统设置 → 隐私与安全性 → 屏幕
录制,勾选你的终端/应用),否则捕获到的画面是黑的。

### 改完代码:把最新版装进 /Applications

用户双击的是 `/Applications/RaptorQR Receiver.app`,它不会跟着源码变。**每次改动本目录
下的代码之后都要重新安装**(否则运行的是旧二进制、旧 bug):

```bash
pnpm host:test      # 仓库根目录:先测试
pnpm host:install   # 构建 release(universal + 本地证书签名)→ 覆盖 /Applications
```

`host/scripts/install_macos_app.sh` 会先退出正在运行的接收端,再 `ditto` 覆盖,最后校验
签名并打印 `arch` / `built at` / `sha256`。确认装的是刚编的那版看 **built at**(和
`codesign -dvvv` 里的 **Signed Time**);`sha256` 用来对 `/Applications` 与 `release/`
是不是同一个文件 —— 签名带时间戳,同样的源码重签一次哈希也会变,别拿它跟上一版比。
签名证书固定(`RaptorQR Local Signing` / `TVA Local Signing`),重装不会重置屏幕录制授权。

## 使用

界面就三块:**顶部状态 → 中间当前传输进度 → 下方已接收文件列表**。

1. 打开 App:**所有显示器自动全屏扫描**,不需要任何操作。
2. 发送端播放二维码后,进度条 / 百分比实时更新;多 source block 时下方会多出
   每条 block 的进度条。
3. 传输完成:文件 → 进度卡变成绿色 `✓ 已接收 <文件>` + 大小 + 路径,同时弹出系统通知,
   文件已在 `~/Downloads`;**文本 → `✓ 已收到文本`,文本直接显示在卡片里并自动进剪贴板**,
   不会写任何文件。
4. 想缩小扫描范围时点右上角 **「框选区域」**(这时才会显示屏幕预览,平时不显示):
   用 ◀ ▶ 切到二维码所在的那块屏,拖拽框选,松手即生效;已设区域时右上角多出
   **「清除区域」**。

- **◀ Display ▶**: 切换预览的显示器(框选就在当前预览的那块屏上进行)。
- **Pause / Resume**: 暂停/恢复捕获。
- **Reset region**: 恢复为扫描整块屏(所有显示器全屏扫)。
- **复制**: 文本卡片右上角,把完整文本再放回剪贴板(卡片里只显示前 8 行)。

发送端的 **Text** 模式没有文件名:**不落盘**,收到后直接进系统剪贴板(UI 里也会显示,
可用「复制」重新复制),直接粘贴即可。无界面版同样只进剪贴板,另外把文本打印到控制台
(超过 2000 字符只打印前 2000 个字符的预览)。

> 剪贴板在 macOS 用 `pbcopy`(强制 `LC_CTYPE=UTF-8`,否则 `C` locale 下中文会被
> `pbcopy` 静默丢掉),Windows 用 PowerShell `Set-Clipboard`,Linux 用 `wl-copy`/`xclip`。
> gpui 窗口版走 gpui 自己的剪贴板实现。

发送端是**循环播放**的,所以接收端会反复解出同一个传输。接收端按
「同一传输 + 同样内容」去重:只在第一次真正写盘,后续轮次不再重复保存
(`file (1)`、`file (2)` 之类不会堆积),UI 也只记录一次。若 `~/Downloads`
里已存在同名且内容完全相同的文件,接收端会直接认为已完成,不重复写。
相反,内容不同的同名文件仍会另存为 `file (1)`。

状态栏里的 `QR/s` 表示每秒解到的二维码数量:显示 `no QR visible` 就说明
屏幕上那块区域没有可见的二维码(常见原因:发送端窗口被别的窗口挡住,
macOS 会冻结被遮挡窗口的动画)。

## Windows 接收端(iced,无需 GPU)

`gpui` 没有 Windows 后端,而且这台机器没有可用 GPU,所以 Windows 上是一个
**iced 窗口**(`src/ui_win.rs`):绘制走 `tiny-skia` 纯 CPU 光栅,呈现走
`softbuffer`(GDI blit),全程不申请任何 D3D/wgpu 适配器。抓屏也换成了 GDI
`BitBlt`(`src/capture_win.rs`)——`xcap` 的 Windows 后端是 DXGI 桌面复制,
没有真显卡时 `IDXGIOutputDuplication` 建不起来。

双击 exe 就是窗口版:状态胶囊、进度卡、已接收列表、`框选区域` 拖拽选区域
(选区只影响那一块屏,其余屏仍全屏扫)。窗口版之外仍然保留无界面版:

```powershell
raptorqr-host.exe                                  # 窗口版(默认)
raptorqr-host.exe --headless                       # 无界面版,参数即交互
raptorqr-host.exe --headless --once                # 收到第一个传输就退出(脚本/测试用)
raptorqr-host.exe --headless --display 2 --region 300,200,900,700   # 只扫第 2 块屏的这块区域
raptorqr-host.exe --check                          # 体检:逐屏尺寸 / 亮度 / 解到几个二维码
```

窗口版与无界面版共用同一套捕获/扫描/解码/保存链路(`src/app.rs` 是共用内核,
`src/ui.rs` 与 `src/ui_win.rs` 只是两个外壳)。无界面版参数:

| 参数 | 作用 |
| --- | --- |
| `--headless` | 强制无界面(macOS/Linux 上想看控制台输出时用) |
| `--out DIR` | **文件**的输出目录,默认用户 `Downloads`(文本不落盘,直接进剪贴板) |
| `--display N` | 只扫第 N 块屏(1 起,编号同 `--check`) |
| `--region x,y,w,h` | 只扫该屏的一块区域(物理像素,屏幕左上角为原点) |
| `--once` | 收到第一个传输(文件或文本)后退出 |

- 每 `0.5 s` 刷新一行状态:进度 / 已解符号数 + 速率 / 传输包数。
- 收到文件打印 `✓ 已接收 <文件> (<大小>) → <路径>`;发送端循环播放的同一个
  流转只会写盘一次(不堆 `file (1)`)。
- 窗口版没有**系统通知**:收到东西时靠应用内卡片和列表,不弹 toast(见已知限制)。
- 设了 `--region` 时只扫那一块区域(其余显示器不扫),这是缩小扫描范围的正规做法。
- 窗口版也认 `--region` / `--display`:相当于开局就帮你框好选区,不用再点一遍
  **框选区域**。但 `--out` / `--once` 只属于无界面版(窗口里没有对应概念),
  命令行带了这两个参数时仍然走控制台。
- exe 是**控制台子系统**(这样 `--check` / `--headless` 才有输出)。双击运行时
  Windows 会给它配一个控制台窗口,程序会把它隐藏起来;从 `cmd`/PowerShell 里启动
  (控制台和 shell 共用)时则不会隐藏,免得把你的终端一起藏了。
- GDI 抓屏**不需要屏幕录制权限**;但锁屏、独占全屏的游戏、DRM 视频会抓到全黑,
  页脚会明确提示这一点。

构建:

```powershell
cargo build --manifest-path host\Cargo.toml --release
# → host\target\release\raptorqr-host.exe
```

在 macOS 上交叉编译(需要 `mingw-w64`,Homebrew 的 `x86_64-w64-mingw32-gcc` 即可,
不需要 MSVC):

```bash
git clone https://github.com/tuean/RaptorQR && cd RaptorQR
cargo build --manifest-path host/Cargo.toml --release --target x86_64-pc-windows-gnu
# → host/target/x86_64-pc-windows-gnu/release/raptorqr-host.exe
```

这是一份 **GNU(mingw)目标**的 exe:不依赖 MSVC 运行库,拖到 Windows 上双击即可。

不想自己编译:**[Releases](https://github.com/tuean/RaptorQR/releases/latest) 里的
`RaptorQR-Receiver-windows-x64.zip` 就是同一个 exe**(附带中文 `使用说明.txt`)。

或直接用仓库里的 GitHub Actions 工作流 **Windows receiver**:在 `windows-latest`
上跑 `cargo test` 并产出 `.exe`(Actions → 对应 run → Artifacts)。

## 多显示器

- **默认扫描所有显示器**(每块屏全屏找码),所以 QR 在哪块屏都能收到。
- 每块屏各自节流解码(100 ms/屏),互不抢占。
- 想缩小范围:点 **◀ Display ▶** 把预览切到目标屏,再在预览上拖拽框选;
  选区记录在**哪块显示器 + 该屏像素坐标**上,只有那块屏会用选区裁剪,
  其他屏仍全屏扫。
- 终端自检可以直接看出 QR 在哪块屏:

  ```bash
  "RaptorQR Receiver.app/Contents/MacOS/raptorqr-host" --check
  # displays: 3
  #   [1] Display #41061 — 1710×1107 logical (primary)
  #   [2] Display #65535 — 3440×1440 logical
  # [display 2] ...
  #   QR codes decoded: 4
  ```

  `--display N` 只看第 N 块(1-based),`--region x,y,w,h` 只在该屏内裁一块。

默认捕获 8 fps、每块屏解码间隔 100 ms;QR 解码支持一帧多码(发送端
4 码并行播放也 OK)。

## 架构

```
src/protocol.rs   8 字节传输头 + packed word + CRC32C(移植自 packets/raptorqr-core/src/protocol)
src/raptorq.rs    RaptorQ FEC 解码会话:RFC 6330 block 几何 + raptorq crate + inflate + 文件名前置块
src/transfer.rs   会话跟踪:包头→会话路由→重组→保存
src/qrscan.rs     rxing(ZXing 纯 Rust 移植)QR 解码,输出二进制载荷
src/capture.rs    xcap 屏幕捕获(monitor-local 坐标)
src/ui.rs         gpui UI:预览 + 拖拽选区 + 进度 + 传输记录;后台线程做捕获+解码
```

关键协议事实(与 TS 端一一对应):

- 传输包 = 8 字节头 + 载荷 + CRC32C(小端);`symbolIndex == 31` 表示 RaptorQ 包。
- RaptorQ 载荷 = 4 字节 Payload ID(1 字节 source block 号 + 24 位 ESI,大端)+ `T` 字节符号;
  `T = 传输载荷长度 - 4`,由收到的包长度推断。
- 接收端从包头 `dataLength`(预处理后长度)和 `T` 推出 source block 几何
  (`Z = ceil(Kt / 56403)`),与发送端 wasm wrapper 完全一致。
- 解出后若 `compressed` 标志置位则 raw-deflate 解压;文件模式再剥掉
  `[nameLen][name][mimeLen][mime][data]` 前置块。

## Guest 端:单文件 HTML 发送端

不需要 Node、不需要联网,把 web 发送端打成**一个自包含 HTML**(内联 JS/CSS/两个
WASM codec/全部 worker),拷进隔离虚拟机双击打开即可:

```bash
pnpm guest:build     # 仓库根目录
# 产物:apps/web/dist-single/index.html  (~5.4 MB, 唯一文件)
```

在该页面里选择要传出的文件 → 点 **Start Live QR**,二维码动画就会播放。
（单文件构建会跳过 PWA 预缓存与 Service Worker 注册,因为旁边没有 sw.js/manifest。）

## 完成提示

传输完成后(且只在真正写入新文件时):

- **系统通知**:`RaptorQR — 文件已接收` / `文件名 · 1.4 MB → ~/Downloads/...`,带提示音。
  文本则弹 `RaptorQR — 文本已复制到剪贴板` / `首行… · 1.2 万 字符`。
  用的是系统自带的 `osascript display notification`,没有额外依赖。
  想先确认权限是否放行,可以跑一次 `./target/release/raptorqr-host --notify-test`。
  用 `RAPTORQR_NO_NOTIFY=1` 可关闭通知。
- **应用内**:文件是绿色横幅 `✓ 已接收 <文件名> · <大小> · <路径>`;文本是
  `✓ 已收到文本 · <大小> · 已复制到剪贴板` 加正文预览和「复制」按钮,历史记录在其下方。

文件名来自发送端,属于不可信输入,拼进 AppleScript 前会转义引号/反斜杠/换行
(`src/notify.rs` 有对应单测),避免脚本注入。

## 诊断开关

| 环境变量 / 参数 | 作用 |
| --- | --- |
| `--check [--region x,y,w,h]` | 抓一帧,报告尺寸/亮度/解到的二维码数量与包头信息;用来确认屏幕录制权限和框选区域 |
| `--notify-test` | 用真实代码路径发一条示例通知,验证系统通知权限 |
| `RAPTORQR_DEBUG=1` | 在 stderr 打印每次解码的区域、解到的二维码数、进度、耗时 |
| `RAPTORQR_FAKE_SCREEN=<文件或目录>` | 用 PNG 帧回放代替真实屏幕抓取(调试/演示用,配合 `scripts/capture_singlefile_frames.mjs` 的产物) |
| `RAPTORQR_NO_NOTIFY=1` | 关闭完成通知 |

## 测试

```bash
cd host
cargo test
```

需要 fixture 的用例(下面两个文件)在缺 fixture 时会**跳过**而不是失败,所以
新克隆的仓库直接 `cargo test` 也能跑(Win/mac 通用)。

`tests/roundtrip.rs` 是跨语言集成测试:先用真实发送端 RaptorQ WASM 编码器
生成传输包(`node scripts/encode_fixture.mjs`,需要先 `pnpm install`),
Rust 端解码并逐字节比对。覆盖三个场景:

- 文本 + deflate 压缩
- 文件(文件名/MIME 前置块)+ 不可压缩数据
- 12 MB 多 source block(RFC 6330 分块几何)

`tests/singlefile_e2e.rs` 是**真正的端到端测试**:用无头 Chromium 驱动上面那个
单文件 HTML,把它画到 canvas 上的 QR 帧抓成 PNG,再交给 Rust 侧完整解码:

```bash
pnpm guest:build
cd host && node scripts/capture_singlefile_frames.mjs \
  ../apps/web/dist-single/index.html tests/fixtures/singlefile
cargo test --test singlefile_e2e
```

覆盖链路:单文件 HTML 发送端 → encode worker → RaptorQ WASM → fast_qr canvas
→ PNG → 灰度 → rxing 多码解码 → 传输协议 → RaptorQ FEC → inflate/前置块 → 原始字节。
（唯一没被自动化覆盖的是最后的 OS 屏幕抓取:`xcap` + 屏幕录制权限。）

## 构建说明

- gpui 默认在编译期调用 `xcrun metal` 编译 Metal shader,而只装
  CommandLineTools(没有完整 Xcode)时会失败。因此 `Cargo.toml` 启用了 gpui 的
  `runtime_shaders` feature(shader 改为运行时编译),这样只装 CLT 也能 `cargo run`。
- 首次运行需要在 系统设置 → 隐私与安全性 → 屏幕录制 里授权,否则捕获全黑。
- gpui 只作为 **非 Windows** 依赖(`[target.'cfg(not(windows))'.dependencies]`);
  Windows 构建不需要它,也不需要 Metal/图形栈。Windows 侧的 iced 必须
  `default-features = false`(否则会编进 wgpu,无 GPU 机器上窗口全黑)。
- 检查 Windows 目标能否编译(在 mac 上即可,无需链接器):
  `cargo check --target x86_64-pc-windows-msvc`。

## 已知限制

- 坐标按物理像素;Retina 屏下若发送端按逻辑像素渲染,区域会偏小,可在预览上重新框选。
- macOS 14+ 抓屏走 ScreenCaptureKit 的 `SCScreenshotManager.captureImageWithFilter`
  (filter = 整块 display,config 宽高 = 物理像素, `showsCursor=false`)。
  `CGWindowListCreateImage` 每次调用都在 SkyLight 里泄漏一个 `CGRect` 字典
  (约 176 B,探针 4.7 次/秒 → 一天 340 MB),现在只在 macOS 13 上走旧路径。
  不要用 `SCScreenshotManager.captureImage(in:)`: 它会把每个 CGImage + IOSurface
  留到进程退出。`xcap` 仍用于 `display_list()` 的显示器元数据。
- Windows 端有窗口了(iced + tiny-skia + softbuffer),但**没有系统通知**:收到
  文件/文本只有应用内卡片与列表,不弹 toast(iced 的 `window::latest()` 是
  「返回 Id 的消息」,与本应用的 `Message` 枚举不同型,留到后面再做)。也没有
  应用图标与安装包(NSIS),目前就是单个 exe。
- Windows 端抓屏走 GDI `BitBlt`:锁屏、独占全屏的游戏、DRM 视频会抓到全黑;
  抓屏范围是「选区」所以成本随面积线性,选区越大越费 CPU。
- Windows 端尚未在真机上验证过(`pnpm host:test` 只覆盖 macOS 侧;Windows 侧
  目前靠 `cargo check --target x86_64-pc-windows-msvc` + 交叉编译保证能编过)。
  第一次上机请先 `raptorqr-host.exe --check` 确认逐屏尺寸/亮度正常。
- 设计取舍与未做项见 [docs/windows-no-gpu-ui.md](../docs/windows-no-gpu-ui.md)。
