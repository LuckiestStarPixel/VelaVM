<p align="center">
  <img src="art/logo/touchbox-logo.svg" alt="VelaVM" width="720">
</p>

# VelaVM

**English** | [简体中文](README.zh-CN.md)

> **Renamed:** VelaVM is the new name of the project formerly known as TouchBox. The repository URL and the internal data-folder name remain `TouchBox` for compatibility.

VelaVM runs classic iPhone OS and iOS on **Android, Linux, Windows and macOS**. It is a standalone app that grew out of [LightTouch](https://github.com/blake-lucas/LightTouch) and [Light Touch for Mac](https://github.com/samhenrigold/LightTouchMac), and it carries their engine ([qemu-ios](https://github.com/blake-lucas/qemu-ios)) and their licences.

The interface is drawn in whichever style you prefer — **Settings › Display › Style** switches between the glossy
iOS 6 world of pinstriped backgrounds and bevelled controls, and the flat iOS 7 one, light or dark. It speaks
English and Simplified Chinese, follows the computer's language by default and switches in
**Settings › Display › Language**.

One desktop app runs on Linux, Windows and macOS; Android has its own touch UI. Every version sets up a device for you from Apple's IPSW: pick a device and iOS version, and VelaVM downloads and prepares it. Each device keeps its own storage. The default data folder sits in `data` beside the program, and **Settings › Device › Data folder** moves it anywhere else.

[Download the latest release](https://github.com/LuckiestStarPixel/TouchBox/releases/latest). VelaVM is still early and things can change between versions. Android has had the most testing.

## Current platforms

| Platform | Build | Status |
| --- | --- | --- |
| Android | APK, ARM64 (Android 10+) | The main test platform, on a Poco F3 and a Pixel 10. First launch walks you through preparing a device from an IPSW on the phone. Graphics, audio, touch, tilt, internet inside iOS and IPA installs work, and the Legacy Store can be browsed like the website, with several installs queued in the background. |
| Linux | x86_64 AppImage | The desktop app. Prepares devices from an IPSW; accelerated graphics, audio, internet inside iOS, the Legacy Store and IPA installs work. Needs glibc 2.31 or later (Debian 11, Ubuntu 20.04 and newer). |
| Windows | x86_64 EXE | The same app as on Linux, one file to download and run. Preparing devices, graphics, audio, Legacy Store installs and internet confirmed on Windows 10 and 11. |
| macOS | Apple Silicon app ZIP | The same app as on Linux. Preparing devices, running them and Legacy Store installs checked on an M-series Mac; internet not yet. Needs macOS 26. The app isn't notarized: the first time, allow it in System Settings › Privacy & Security. |

## Devices

| Device | iOS | Status |
| --- | --- | --- |
| iPod touch 2G | 3.1.3 | **Tested**: the main target, fastest. Games such as Flight Control and Jetpack Joyride run at or near 60 fps on recent phones. |
| iPod touch 2G | 4.2.1 | **Tested** |
| iPod touch 3G | 4.2.1 | **Tested** |
| iPod touch 4G | 6.1.6 | **Tested**: on a Pixel 10, Infinity Blade and Infinity Blade II run at full speed and Epic Citadel at 60 fps. Most other games, such as Jetpack Joyride, Doodle Jump and Real Racing, run at or near 60 fps on recent phones. |
| iPhone 3GS | 5.1.1 | **Tested**. Its microphone isn't supported yet (it records silence). |
| iPhone 4 | 4.2.1, 4.3.5, 6.1.3 | **Tested** |
| iPad | 5.1.1 | **Tested** |
| iPod touch 1G, original iPhone | iPhone OS 1 | **Doesn't start yet**: they stop at a white screen after they are set up. |
| Others in the [firmware catalog](Portable/firmware/firmware-catalog.json) | up to iOS 7 | Can be prepared and tried; not yet checked on VelaVM. [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md) records what has been run. |

## Getting started

Install the APK on Android, or unpack the build for your computer, and choose **Get started**. Pick a device and iOS version, and VelaVM downloads iOS and prepares it (the iPod touch 2G on iOS 3.1.3 takes about a minute). You don't need any files of your own; if you already have the IPSW, you can choose it instead of downloading. The iPod touch 1G and 2G and the original iPhone also need a boot file, which VelaVM downloads for you. [docs/ASSETS.md](docs/ASSETS.md) says where everything comes from.

Then start the device. Use the on-screen Home, Sleep/Wake and volume buttons, and **Stop** to shut iOS down cleanly. Each device keeps its own storage, and the prepared system is never changed. VelaVM keeps that data in a `data` folder beside the program by default, so an unpacked copy carries its devices with it; **Settings › Device › Data folder** moves it somewhere else (the change applies at the next start), and a copy installed where it can't write (such as Program Files) keeps it in `%LOCALAPPDATA%\TouchBox\App` instead.

Full screen draws the same device body as the window, Home button included, with the key bar docked under it, so nothing covers the guest's own bottom bar. **Ctrl+Shift+H** (or **F12**) is the boss key: it hides the window and pauses the guest at once; bring the window back from the taskbar and it resumes.

On a computer the mouse is your finger: click to tap and drag to swipe. Hold Alt (Option on a Mac) while dragging to pinch or rotate with two fingers, and add Shift to move two fingers together. Typing on your keyboard types into iOS (through VelaVM's guest agent, so text fields fill in as if tapped); Backspace, Return and pasted text work too. **Ctrl+H** is Home, **Ctrl+P** is Sleep/Wake, **Ctrl+plus** and **Ctrl+minus** set the volume, and the arrow keys tilt the device for games you steer by tilting. **Ctrl with the scroll wheel**, **Ctrl+=** and **Ctrl+−** make the device and its screen larger or smaller (also **Settings › Display › Screen size**), and **Ctrl+0** fits it again. The **?** button beside Settings lists them all. The device list on the left holds every device you've set up, the bag button opens the Legacy Store, and full screen, rotation for landscape apps, screenshots and a performance overlay are a click away.

**Settings › Network** gives iOS internet access, on Android and on computers: your own connection, or the Internet Archive's Wayback Machine at a date you choose, so websites look as they did when that iOS was current. It's off until you turn it on, and changes apply while the device runs.

**Settings › Display › Style** switches between **Flat** (iOS 7: plain panes, hairline separators, green switches — the default) and **Skeuomorphic** (iOS 6: glossy blue title bars, pinstripes, bevelled switches, keys and settings icons). Pages slide in from the side and switches glide as they change. **Settings › Display › Language** switches the interface between following the system, English and Simplified Chinese (简体中文). A Chinese interface takes a Chinese font from the computer (Microsoft YaHei, SimHei or SimSun on Windows; PingFang on macOS; Noto Sans CJK on Linux); `TOUCHBOX_FONT` (and `TOUCHBOX_FONT_INDEX` for a face inside a `.ttc`) points it at a font file of your own.

## Mirrors (optional)

VelaVM fetches firmware catalogues from Apple and ipsw.me, the Legacy Store from legacystore.app, and jailbreak files from GitHub. Every download tries the address itself first, so you only need a mirror when one of those hosts is unreachable on your network. Point the variables at a mirror you trust; there is no built-in one.

- `TOUCHBOX_MIRROR` — a prefix put in front of a whole GitHub URL. It covers `github.com`, `raw.githubusercontent.com`, `codeload.github.com` and `objects.githubusercontent.com`.
- `TOUCHBOX_ARCHIVE_MIRROR` — the same idea for `archive.org` hosts, which several Legacy Store downloads redirect to (`ia*.us.archive.org`).

## Performance

Guests run through QEMU's TCG dynamic translation; there is no hardware virtualization of the guest CPU. Much of this fork's engine work is speed: cross-page chaining, indirect-branch caches, fewer big-lock waits, and a faster OpenGL ES path. The history and measurements are in [docs/PERFORMANCE.md](docs/PERFORMANCE.md). On Android the vCPU is kept on the phone's fast cores. The performance overlay shows host-side engine load and memory, not CPU use inside iOS.

## Building and contributing

The desktop app and `firmwarekit` (the preparer every platform uses) are one Rust workspace: `cargo build` ([docs/DESKTOP.md](docs/DESKTOP.md)). `scripts/build.sh` builds the engines, the Android APK and (on a Mac, over ssh) the guest tools; `scripts/build-release.sh` builds a release for all four platforms. [docs/BUILDING.md](docs/BUILDING.md) covers the inputs, and [CONTRIBUTING.md](CONTRIBUTING.md) the repository layout, firmware preparation, tests and style. Development happens on `dev/*` branches of this repository and the engine; releases come from `main`.

## License and credits

VelaVM is free software under GPL version 2 or, at your option, any later
version; see [LICENSE](LICENSE). It grew out of LightTouch, so LightTouch's
licence and attribution travel with it — see
[LICENSE-LightTouch](LICENSE-LightTouch), which is also shown in
**Settings › Licenses** as "LightTouch-LICENSE". Upstream authorship and
licenses are retained.

It builds on [LightTouchMac](https://github.com/samhenrigold/LightTouchMac),
[qemu-ios](https://github.com/samhenrigold/qemu-ios),
[QEMU](https://www.qemu.org),
[devos50's qemu-ios](https://github.com/devos50/qemu-ios),
[libimobiledevice](https://libimobiledevice.org), libusbmuxd, libplist, libtatsu,
the upstream usbmuxd fork, iBoot32Patcher, FFmpeg, GLib, libslirp, PCRE2, pixman,
OpenSSL, egui and the Rust crates listed on each app's licence page. Preserve each package's bundled license and
source notices.

iPhone, iPod touch and iPad are trademarks of Apple Inc. VelaVM is not
affiliated with Apple.
