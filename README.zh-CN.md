<p align="center">
  <img src="art/logo/touchbox-logo.svg" alt="TouchBox" width="720">
</p>

# TouchBox

[English](README.md) | **简体中文**

TouchBox 在 **Android、Linux、Windows 和 macOS** 上运行经典的 iPhone OS 与 iOS。它是独立的程序，从 [LightTouch](https://github.com/blake-lucas/LightTouch) 与 [Light Touch for Mac](https://github.com/samhenrigold/LightTouchMac) 发展而来，并沿用它们共享的 [qemu-ios 引擎](https://github.com/blake-lucas/qemu-ios) 与许可证。

界面可以是你喜欢的样子：在**设置 › 显示 › 风格**里切换带光泽的 iOS 6 拟物外观（细条纹背景、立体控件）和 iOS 7 扁平外观，深色浅色均可。界面支持英文与简体中文，默认跟随电脑的系统语言，也可在**设置 › 显示 › 语言**里手动切换。

桌面版同一套程序可用于 Linux、Windows 和 macOS；Android 有独立的触屏界面。每个版本都能用 Apple 的 IPSW 为你自动准备设备：选择机型和 iOS 版本，TouchBox 会下载并完成准备。每台设备各自保存自己的存储。默认的数据目录是程序旁边的 `data`，可以在**设置 › 设备 › 数据目录**里改到别处。

[下载最新版本](https://github.com/LuckiestStarPixel/TouchBox/releases/latest)。TouchBox 仍在早期阶段，版本之间可能有较大变化。Android 平台测试得最多。

> 国内下载较慢时，可在任意 GitHub 链接前加上镜像前缀 `https://gh-proxy.cn/`，例如
> `https://gh-proxy.cn/https://github.com/LuckiestStarPixel/TouchBox/releases/latest`。
> 若官方入口提示额度用尽，可改用 `https://eo.gh-proxy.cn/` 前缀。

## 演示视频

以下两段视频均录制于 Pixel 10，点击可在 YouTube 观看。

| iPod touch 4G，iOS 6.1.6 | iPod touch 2G，iOS 3.1.3 |
| --- | --- |
| [![iPod touch 4G 在 iOS 6.1.6 上运行 TouchBox](https://img.youtube.com/vi/ciXvzyemLPk/hqdefault.jpg)](https://www.youtube.com/watch?v=ciXvzyemLPk) | [![iPod touch 2G 在 iOS 3.1.3 上运行 TouchBox](https://img.youtube.com/vi/56bAQQgPxfk/hqdefault.jpg)](https://www.youtube.com/watch?v=56bAQQgPxfk) |

## 当前平台

| 平台 | 构建产物 | 状态 |
| --- | --- | --- |
| Android | APK，ARM64（Android 10 及以上） | 主要测试平台，在 Poco F3 和 Pixel 10 上测试。首次启动会引导你在手机上用 IPSW 准备设备。图形、音频、触控、重力感应、iOS 内的网络访问和 IPA 安装均可使用；经典商店可以像网站一样浏览，并支持多个安装任务在后台排队。 |
| Linux | x86_64 AppImage | 桌面版程序。可用 IPSW 准备设备；硬件加速图形、音频、iOS 内网络、经典商店和 IPA 安装均可用。需要 glibc 2.31 或更高版本（Debian 11、Ubuntu 20.04 及更新）。 |
| Windows | x86_64 EXE | 与 Linux 版相同的程序，单个文件下载即可运行。设备准备、图形、音频、经典商店安装和网络已在 Windows 10、11 上验证。 |
| macOS | Apple Silicon 应用 ZIP | 与 Linux 版相同的程序。设备准备、运行和经典商店安装在 M 系列 Mac 上验证；网络尚未验证。需要 macOS 26。应用未签名公证：首次运行时请在“系统设置 › 隐私与安全性”中允许打开。 |

## 设备支持

| 设备 | iOS | 状态 |
| --- | --- | --- |
| iPod touch 2G | 3.1.3 | **已测试**：主要目标机型，速度最快。Flight Control、Jetpack Joyride 等游戏在较新手机上可达到或接近 60 fps。 |
| iPod touch 2G | 4.2.1 | **已测试** |
| iPod touch 3G | 4.2.1 | **已测试** |
| iPod touch 4G | 6.1.6 | **已测试**：在 Pixel 10 上，Infinity Blade 与 Infinity Blade II 全速运行，Epic Citadel 达到 60 fps。Jetpack Joyride、Doodle Jump、Real Racing 等大多数其他游戏在较新手机上可达到或接近 60 fps。 |
| iPhone 3GS | 5.1.1 | **已测试**。暂不支持其麦克风（录制为静音）。 |
| iPhone 4 | 4.2.1、4.3.5、6.1.3 | **已测试** |
| iPad | 5.1.1 | **已测试** |
| iPod touch 1G、初代 iPhone | iPhone OS 1 | **尚无法启动**：准备完成后停留在白屏。 |
| [固件目录](Portable/firmware/firmware-catalog.json) 中的其他机型 | 最高 iOS 7 | 可以尝试准备；尚未在 TouchBox 上验证。[docs/COMPATIBILITY.md](docs/COMPATIBILITY.md) 记录了已经运行过的组合。 |

## 快速开始

在 Android 上安装 APK，或在电脑上解压对应构建，然后选择 **Get started**（开始）。选择机型和 iOS 版本后，TouchBox 会下载 iOS 并完成准备（iPod touch 2G + iOS 3.1.3 大约需要一分钟）。你不需要自备任何文件；如果你已经有 IPSW，也可以直接选择它而不下载。iPod touch 1G、2G 和初代 iPhone 还需要引导文件（boot ROM），TouchBox 会自动下载。文件的具体来源见 [docs/ASSETS.md](docs/ASSETS.md)。

随后启动设备。使用屏幕上的 Home、睡眠/唤醒和音量按键，用 **Stop** 正常关闭 iOS。每台设备各自保存存储，已准备好的系统本身不会被改动。这些数据默认放在程序旁边的 `data` 文件夹里，解压即用的副本因此会把设备一起带走；在**设置 › 设备 › 数据文件夹**里可以改到别处（下次启动生效）。如果程序装在无法写入的位置（例如 Program Files），则会改用 `%LOCALAPPDATA%\TouchBox\App`。

全屏时同样会画出与窗口一致的设备机身和 Home 键，按键条停靠在机身下方，不会遮住 iOS 自己的底栏。**Ctrl+Shift+H**（或 **F12**）是老板键：按下立刻隐藏窗口并暂停模拟器，从任务栏恢复窗口后自动继续。

在电脑上，鼠标就是你的手指：点击是轻点，拖动是滑动。拖动时按住 Alt（Mac 上为 Option）可用两指捏合或旋转，再加 Shift 可让两指一起移动。直接打字会输入到 iOS 里（经由 TouchBox 的客户机代理，效果等同于点击输入框后键入），退格、回车与粘贴同样有效。**Ctrl+H** 是 Home，**Ctrl+P** 是睡眠/唤醒，**Ctrl+加号** 和 **Ctrl+减号** 调节音量，方向键用于倾斜设备以游玩重力感应游戏。**Ctrl + 滚轮**、**Ctrl+=** 与 **Ctrl+−** 可以放大或缩小设备与屏幕（也可在**设置 › 显示 › 显示大小**里调整），**Ctrl+0** 恢复适配大小。“设置”旁的 **?** 按钮列出了全部快捷键。左侧设备列表保存你准备好的所有设备，书包按钮打开经典商店，全屏、横屏旋转、截图和性能浮层都只需一次点击。

**设置 › 网络** 可为 iOS 提供网络访问（Android 与电脑均支持）：使用你自己的网络，或使用 Internet Archive 的 Wayback Machine 并选择某个日期，让网页回到那个 iOS 版本的年代。该功能默认关闭，开启后立即生效，设备运行中也可以修改。

## 性能

访客系统通过 QEMU 的 TCG 动态翻译运行，访客 CPU 没有硬件虚拟化。这个分支的引擎工作很大一部分围绕速度：跨页链接、间接分支缓存、减少大锁等待，以及更快的 OpenGL ES 路径。相关历史与测量数据见 [docs/PERFORMANCE.md](docs/PERFORMANCE.md)。在 Android 上，vCPU 会保持在手机的快速核心上。性能浮层显示的是宿主机侧引擎负载与内存占用，而不是 iOS 内部的 CPU 使用率。

## 构建与贡献

桌面程序和 `firmwarekit`（各平台共用的准备工具）同属一个 Rust workspace：`cargo build`（见 [docs/DESKTOP.md](docs/DESKTOP.md)）。`scripts/build.sh` 构建引擎、Android APK 以及（在 Mac 上通过 ssh）访客工具；`scripts/build-release.sh` 构建四个平台的发行版。[docs/BUILDING.md](docs/BUILDING.md) 说明所需的输入文件，[CONTRIBUTING.md](CONTRIBUTING.md) 说明仓库结构、固件准备、测试与代码风格。开发在本仓库与引擎的 `dev/*` 分支上进行，发行版来自 `main`。

### 在 Windows 上本机构建（MinGW）

本仓库的 Windows 版按 GNU（MinGW）目标构建，不需要 MSVC：

1. 安装 Rust（`x86_64-pc-windows-gnu` 工具链）与 MSYS2。
2. 在 MSYS2 中安装 `mingw-w64-x86_64-gcc`、`mingw-w64-x86_64-openssl`、`mingw-w64-x86_64-pkgconf`、`mingw-w64-x86_64-cmake`、`mingw-w64-x86_64-ninja`、`mingw-w64-x86_64-make`、`mingw-w64-x86_64-binutils`、`nasm`、`perl`、`make`、`diffutils`、`patch`、`unzip`。
3. 确认 `.cargo/config.toml` 中指定的链接器 `x86_64-w64-mingw32-gcc-posix` 存在（MSYS2 的 gcc 本身即为 posix 线程模型，可复制一份改名）。
4. 设置 `OPENSSL_DIR=<MSYS2>/mingw64` 与 `PKG_CONFIG_PATH=<MSYS2>/mingw64/lib/pkgconfig` 后运行 `cargo build`。

**设置 › 显示 › 风格** 可在 **扁平**（iOS 7：纯色面板、细分隔线、绿色开关，默认为此）与 **拟物**（iOS 6：带光泽的蓝色标题栏、细条纹背景、立体开关、按键与设置图标）之间切换。切换页面时页面会从一侧滑入并淡入，开关也会滑动过渡。**设置 › 显示 › 语言** 可在“跟随系统 / English / 简体中文”之间切换界面语言。中文界面会自动使用系统中文字体（微软雅黑、黑体、宋体等），也可用环境变量 `TOUCHBOX_FONT` 指定字体文件、`TOUCHBOX_FONT_INDEX` 指定字体集合中的字面。

## 网络受限时

TouchBox 会从 Apple 与 ipsw.me 获取固件目录，从 legacystore.app 获取经典商店内容，并从 GitHub 获取越狱所需文件。如果这些地址在你的网络下无法访问，可以用两个环境变量把它们接到镜像：

- `TOUCHBOX_MIRROR`：加在完整 GitHub 地址前面的前缀（默认 `https://eo.gh-proxy.cn/github/`），适用于 `github.com`、`raw.githubusercontent.com`、`codeload.github.com` 与 `objects.githubusercontent.com`；设为空字符串即可关闭镜像。
- `TOUCHBOX_ARCHIVE_MIRROR`：同样的前缀，用于 `archive.org` 的站点——经典商店的不少下载会重定向到 `ia*.us.archive.org`。不设置时不会走镜像。

每个下载都会先直连，只有直连失败时才改用镜像，所以网络正常时不会绕道。

## 许可证与致谢

TouchBox 是自由软件，采用 GPL 第 2 版或（由你选择）任何更高版本；见 [LICENSE](LICENSE)。TouchBox 由 LightTouch 发展而来，因此随附 LightTouch 的许可证与署名——见 [LICENSE-LightTouch](LICENSE-LightTouch)，应用内的“设置 › 许可证”也会以 “LightTouch-LICENSE” 显示。上游的作者身份与许可证均予以保留。

本项目建立在 [LightTouchMac](https://github.com/samhenrigold/LightTouchMac)、
[qemu-ios](https://github.com/samhenrigold/qemu-ios)、
[QEMU](https://www.qemu.org)、
[devos50 的 qemu-ios](https://github.com/devos50/qemu-ios)、
[libimobiledevice](https://libimobiledevice.org)、libusbmuxd、libplist、libtatsu、
上游 usbmuxd 分支、iBoot32Patcher、FFmpeg、GLib、libslirp、PCRE2、pixman、
OpenSSL、egui 以及各应用许可页中列出的 Rust crate 之上。请保留每个包的许可与来源声明。

iPhone、iPod touch 和 iPad 是 Apple Inc. 的商标。TouchBox 与 Apple 无隶属关系。
