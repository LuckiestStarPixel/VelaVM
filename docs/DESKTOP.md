# Desktop app (Rust)

One app for Linux, Windows and macOS, built with `cargo build --release`. It replaced the Python/Tk launcher, the Linux
SDL worker, the Windows C# helper and the macOS Swift host, which are gone from the repository. It aims for parity with the Android app: preparing
devices from an IPSW (ipsw.me / archive.org), the Legacy Store with specific app versions, IPA installs, and the same
look. Work happens on `dev/desktop` (app) and the engine's `dev/desktop`.

## Layout

| Crate | What it is |
| --- | --- |
| `prismocean-sys` | The shared C++ core (`Portable/`, also used by Android) compiled by `cc`, plus raw bindings to `prismocean.h`. The engine's two ABI headers are vendored in `engine-include/`. |
| `prismocean-core` | Safe wrappers: device library, engine runtime, the worker line protocol, frames over shared memory, app paths. |
| `prismocean-catalog` | The firmware catalog (built in), IPSW and boot ROM downloads, guest tools selection, Legacy Store client, IPA checks. |
| `prismocean-services` | Guest services over the emulated USB cable: the usbmuxd-qemu bridge, usbmux, lockdown (TLS 1.0 via OpenSSL), AFC, installation proxy. |
| `prismocean-model` | All app behaviour without a UI toolkit: devices, sessions, background tasks, settings. |
| `prismocean` | The executable: the egui frontend (`src/ui/`), `worker` mode, developer commands (`list`, `prepare`, `run`). |

Processes: the app, plus one `prismocean worker` per running device (the engine starts once per process). The worker
loads the engine library through the core, plays audio with cpal, writes frames into shared memory the app created,
and speaks JSON lines on stdin/stdout. The UI only renders `Model` state and calls its methods, so the toolkit can be
replaced without touching behaviour.

## Languages

The desktop UI is written in English and translated at display time, so no toolkit or model crate carries strings of
its own: `src/ui/i18n.rs` holds the current language, UI-level helpers (`t`, `text`, `error`) and the `tr!` / `trf!`
macros, while `src/ui/i18n_zh.rs` is the Simplified Chinese table they look up (English is the fallback for anything
missing). `trf!` fills `{name}` placeholders, so a translation can move them around; templates that need a fixed number
of digits format the number first, e.g. `trf!("{w} × {h} cm", w = format!("{:.1}", width))`.

Which language runs is `Settings.language` (`system`, `english` or `chinese`, saved with the other settings); the switch
is Settings › Display › Language. Model crates keep English labels and error lead-ins, and the frontend translates them
where they are shown (`i18n::text`, `i18n::error`).

Chinese characters come from a font already on the computer: `src/ui/fonts.rs` adds the first file it finds (Microsoft
YaHei, SimHei, SimSun or DengXian on Windows, PingFang on macOS, Noto Sans CJK or WenQuanYi on Linux) as the lowest
priority fallback of every text family, so Latin text keeps Inter. `PRISMOCEAN_FONT` points it at another file and
`PRISMOCEAN_FONT_INDEX` picks a face inside a `.ttc`; the log line `Chinese font: <path> (face N)` says what was used.

## Style

Two worlds, both drawn from `src/ui/theme.rs`: **Flat** (the default) is iOS 7, with plain panes, hairline separators,
blue text buttons and green switches; **Skeuomorphic** is iOS 6 — pinstriped backgrounds, glossy blue navigation bars,
white table cells, bevelled switches and keys. `Settings.style` (`skeuomorphic` or `flat`) is the switch in Settings ›
Display › Style; `theme::is_flat()` is what widgets ask, `theme::palette(style, dark)` picks the colours, and
`theme::sidebar(dark)` picks the rail. `src/ui/widgets.rs` paints both: the iOS 6 faces go through `theme::bevel` /
`theme::gradient` / `theme::gloss`, while the flat ones are single rounded fills. Gradients are `epaint::Mesh` strips
(`theme::shade_mesh`) with an anti-aliasing fill underneath; controls shorter than 46 px use one flat colour instead,
where a gradient is invisible and its silhouette would show. Shadows are `theme::drop_shadow`, which stacks faint
rounded rects below the control — never an offset copy of the shape.

Full screen keeps the device body: `src/ui/fullscreen.rs` places the skin with `device_frame::place(.., frame = true)`,
draws `device_frame::paint` and routes the body's Home and side buttons through `home::hardware_buttons`, then docks
the key bar under the body so it never covers the guest's bottom bar. Ctrl+Shift+H or F12 is the boss key: it minimizes
the window and pauses the guest (`paused_for_hidden`), which resumes when the window comes back.

Pages slide in and fade (`mod.rs`, `animate_bool_with_time` on a per-page id; the direction comes from a page depth),
and switches glide with the same animation. In the skeuomorphic style a settings row's icon is a glossy tinted square
(`widgets::icon_square`), flat keeps the tinted glyph.

The keyboard types into the guest: `guest.rs` `type_keys` collects printable keys, Backspace (`\u{8}`), Return (`\n`)
and pasted text, coalesces them for 120 ms and sends one `LT_GUEST_TYPE_TEXT` guest request (`Session::type_text` →
`Portable/src/Runtime.cpp` op `type`, carried out by `it_typein.dylib` in the guest). Because letters are now the
guest's, the hardware buttons need Ctrl: Ctrl+H Home, Ctrl+P Sleep/Wake, Ctrl+plus/minus volume.
`device_frame::zoomed` scales the room the device is placed in (`Settings.screen_zoom`, 0.5–2.5): Ctrl with the scroll
wheel, Ctrl + / Ctrl −, Ctrl+0, or Settings › Display › Screen size.

## When a source is unreachable

`crates/prismocean-catalog/src/mirror.rs` (and the copy in `crates/prismocean-firmware/src/mirror.rs`) route GitHub URLs
through `PRISMOCEAN_MIRROR` when the user sets it — there is no built-in mirror — and `archive.org` URLs through
`PRISMOCEAN_ARCHIVE_MIRROR` (also off unless set). `expand` / `expand_any` return the direct URL first and the mirrored
one second, so a working connection is never routed through a mirror.

## Running from a checkout

```sh
cargo build
PRISMOCEAN_ENGINE=/path/to/libqemu-arm.so PRISMOCEAN_GUEST_TOOLS=/path/to/guest-tools target/debug/prismocean
target/debug/prismocean run <record id> --seconds 60 --shot frame.ppm   # headless session
PRISMOCEAN_FIRMWAREKIT=/path/to/firmwarekit target/debug/prismocean prepare n72ap-7E18 [--ipsw FILE]
PRISMOCEAN_USBMUXD=/path/to/usbmuxd-qemu target/debug/prismocean run <record id> --store "doodle jump"   # or --install App.ipa, --services
```

Windows, cross-built from Linux with the posix-threads MinGW toolchain (`.cargo/config.toml` picks the linker):

```sh
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-posix CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++-posix \
       AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
cargo build --release --target x86_64-pc-windows-gnu --features prismocean-services/vendored-openssl
```

The engine DLL is qemu-ios's MinGW build relinked by `contrib/portable/make-shared-windows.py`; it and its DLLs,
`prismocean-usbmuxd.exe` and `guest-tools/` go in `resources\` beside `prismocean.exe`.

`scripts/release/package-desktop.py` puts a folder together from those pieces, including the notices the licence
page shows (`--notices engine=DIR --notices usb=DIR` for the engine's and the USB bridge's licence texts; the app's
and firmwarekit's are staged from `cargo metadata`):

```sh
python3 scripts/release/package-desktop.py out/PrismOcean-windows-x86_64 --os windows \
    --app target/x86_64-pc-windows-gnu/release/prismocean.exe \
    --firmwarekit target/x86_64-pc-windows-gnu/release/firmwarekit.exe \
    --engine libqemu-arm.dll --usbmuxd prismocean-usbmuxd.exe --guest-tools guest-tools --lib dlls/ \
    --notices engine=notices/engine --notices usb=notices/usb \
    --group-source engine=https://github.com/blake-lucas/qemu-ios --onefile
```

`--onefile` also writes `out/PrismOcean-windows-x86_64.exe`, the release's Windows download: `prismocean.exe` with the
`resources\` folder zipped onto its end and a trailer (offset, length, SHA-256). At each version's first start the app
unpacks it to `%LOCALAPPDATA%\PrismOcean\Runtime\<hash>\` with a progress screen (`crates/prismocean-core/src/bundle.rs`);
later starts and the workers use that folder as it is. A new version unpacks to a folder of its own and removes the
old ones; a folder missing a file, or holding one of another size, is unpacked again. A `resources\` folder beside the
executable still wins (dev builds). Checked in a Windows 10 VM with v0.0.13's engine: the first command unpacks 741 files (~5 s), an iPod
touch 2G prepares and starts from them, the next start reuses them, a second build unpacks to its own folder and
removes the first's, and a deleted engine DLL is unpacked again. The progress screen was checked on Linux under Xvfb
(the VM can't open the app's window, v0.0.13's included). Open: stripping symbols would save ~10 MB of the 75 MB.

`PRISMOCEAN_DATA` overrides the data folder (default `~/.local/share/PrismOcean`, `%LOCALAPPDATA%\PrismOcean\App`,
`~/Library/Application Support/PrismOcean`); `PRISMOCEAN_RESOURCES` the bundled resources folder.
To check the UI where nothing can capture the screen (over ssh), `PRISMOCEAN_UI_SHOT=file.png` saves the window after
`PRISMOCEAN_UI_SHOT_AFTER` seconds and closes it; `PRISMOCEAN_UI_START=1` starts the selected device first.

## Status

| Area | State |
| --- | --- |
| Device library, rename, delete | Done. Devices are added only by preparing them from an IPSW (`.itbase` import is gone, on Android too) |
| Start, stop, recover, pause, mute, screenshot (PNG), frames, touch, buttons, keys | Done (Linux, checked under Xvfb). Like Android: tilt from the arrow keys (accelerometer, plus gyro where the board has one; at rest the device stands upright the way the desktop shows it, turned with Rotate, so iOS turns apps that rotate; left and right rock it like a steering wheel, up and down tip its top away or toward you), and a finger dragged past the screen edge holds there. For mouse users, Alt-drag (Option on a Mac) adds a mirrored second finger to pinch or rotate, Alt+Shift moves two fingers together; the ? button beside Settings opens a Controls dialog listing them (Settings has a summary too). Rotate (dock, full screen menu) turns the device for landscape apps: portrait, Home on the right, Home on the left; clicks and tilt arrows follow the turn. While iOS's display sleeps the screen is black and the drawn Home and Sleep/Wake (or H, P) wake it |
| Theme, device frame, overlay (FPS/basic/full), full screen, settings | Done. The Full overlay has Android's rows: guest CPU, GL, lock and run time per frame from the live detailed-timing capture, and memory. Settings previews the overlay as set and explains the headphones switch |
| Frame inspector (Settings > Diagnostics > Inspect button) | Done like Android's: pauses the guest and charts its last two minutes of frames (overview with range selection, per-frame bars, stats, histogram), saves a report folder under `reports/` in the data folder. With Detailed frame timing on (Settings > Diagnostics) an engine capture runs while the guest does (`profiles/`, newest two kept plus any the inspector claimed), and the inspector splits each frame into GL, lock waits and guest CPU, with the slowest engine events. Reports are named after the app in front (asked of the guest when it pauses). Also from full screen; with detailed timing off, Settings can record a profile for tools/perf/profile.py |
| Prepare from an IPSW (catalog, download, firmwarekit sidecar, adoption) | Done (Linux) with the Rust firmwarekit: n72ap-7E18 prepared in 15 s and n81ap-10B500 in 126 s (keybag and seal boots included), both boot to the lock screen. Closing the window mid-preparation asks first; if PrismOcean ends anyway, firmwarekit ends with it and the next start clears the half-built job and reopens the same preparation (a download resumes). While it runs the device list shows the new device with its progress (click it for the details); the last step before preparing is laid out like Android's |
| Legacy Store, specific versions, IPA install, last crash (Rust usbmux/lockdown/AFC/instproxy over usbmuxd-qemu) | Done (Linux), checked on iPod touch 2G 3.1.3 and 4.2.1 and iPhone 3GS 5.1.1. Matches Android's dev/perf store: tabs for the device's list, Installed (with newer versions), Featured, Charts, Categories and Collections, app pages with screenshots, and an install queue behind a header button, also beside the Legacy Store button on the device page while it holds anything (a ring for progress; cancel until iOS commits, retry, clear finished). Following the guest when it reattaches under a new usbmux id is written but not yet exercised |
| macOS | Everything works on an M-series Mac with an engine built from source (`macOS/build-engine.py`, now with nettle: QEMU has no built-in AES, and without a crypto library the guest's AES engine failed the 4.x+ keybag boot with a CDMA error). The Rust app and firmwarekit build there; the iPod touch 4G 6.1.6 prepares in 41 s and boots to the lock screen, the iPod touch 2G 3.1.3 in 10 s; sessions, the UI (Retina, system theme) and Legacy Store installs work. `package-desktop.py --os macos` makes PrismOcean.app (ad-hoc signed, Homebrew dylibs in Contents/Frameworks, their licences in the engine notices) |
| Windows | Builds by cross-compiling from Linux (below). On real Windows 10/11 (user's RTX 2080 Ti): preparation with the Rust firmwarekit, sessions, GPU drawing and audio work for the iPod touch 2G 3.1.3, 3G 4.2.1, 4G 6.1.6, iPhone 3GS 5.1.1 and iPhone 4 7.1.2. The bundled `prismocean-usbmuxd.exe` is built without libimobiledevice, so unlike usbmuxd-qemu it never pairs with the guest; the app pairs itself there (`lockdown.rs`, `pairing.rs`, as libimobiledevice's `lockdownd_pair`) and stores the record with the daemon. Legacy Store installs and guest networking checked by the user on real Windows with v0.0.12. Under Wine app services can't run (the daemon checks who owns each loopback connection). Prepare works under Wine end to end: the iPod touch 4G 6.1.6 prepares in about 5 minutes (keybag and setup boots included), boots to SpringBoard and stops cleanly. That needed two Windows fixes: flushing firmwarekit's read-only outputs when the device is added, and an engine that sizes new NAND files sparsely instead of through MinGW's `ftruncate` (which refuses to grow a file past the free disk space and crashed under Wine). One prepare out of three timed out in the keybag boot with the engine still running after the guest halted; not reproduced since |
| Game controllers and key bindings (dock: Controls; Settings > Controls) | Done (Linux, under Xvfb with an SDL virtual controller): presets in `<data>/controllers/*.json` (new, duplicate, rename, import/export, delete, switch on by themselves for linked games), the connected controllers and a live view of their sticks, triggers, buttons and motion sensors, and bindings: tap (hold, toggle or repeat), swipe, on-screen joystick (its finger toggled by the stick's click by default, or down while a button is held, or while the stick is pushed past a nudge; it lands on the stick's centre and stays there 50 ms before following, so a game reading touches once a frame sees it start there, then glides to where the stick points, a full push in 50 ms at speed 1 (a Speed slider slows it), so a stick let go at once slides back to the centre; an optional button lifts it and touches the stick's centre while held, for games that fire with a tap on the stick), look around (a game's camera: the stick drags a finger across an area at its pace, landing again before the edge, resting a moment before lifting, with an optional button that taps the look area; a stick binding's tap is a finger that follows its button, down at least 60 ms so a quick click registers, with 70 ms up either side by default so a game reading touches once a frame sees each lift (35 ms was too short for Battle Bears Zombies, held to 30 frames a second; Tap lift under More options sets it, 20 to 200 ms, once a tap button is bound), and a click while it's down taps once more after it, however many came, so fast clicking never queues taps; a locked mouse's click pressed and let go within one frame still counts; with Mouse looks, a click on the screen locks the mouse to the game, its raw movement drags the finger and its buttons bind like keys (left click taps by default), holding Free the mouse (Ctrl by default) makes it a finger for the game's buttons and menus, moving a pointer drawn as a bubble that stops at the screen's edges (the real cursor stays hidden and locked), and Escape switches the mouse between looking and being a finger, to reach PrismOcean's own controls), a pointer over an area with a touch input held or toggled (Dolphin-style, returning to the center, gliding at a set speed or jumping straight there; or a cursor that stays), flick to swipe, tilt from a stick (resting as chosen: upright facing you as shown, tipped back as held, flat on a table, face down, on its left or right side, or upside down, the stick leaning it from there about the player's line of sight and the left-right line, and held there while the binding is in use instead of the app's upright rest; an optional Set level button keeps the lean the stick gives now as the rest, the stick then leaning on from there once it's been let go, and pressed with the stick let go goes back to the chosen rest; switching presets forgets it), tilt from the controller's motion sensors (level is the controller lying flat, or held as it was at Set level, and it is the device lying flat on a table whichever way the screen is shown; rolling the controller lowers the device's side as shown and raising its far edge (the triggers) raises the device's top, as a board would; the gyroscope turned the same way; while such a controller is there, its level replaces the app's upright rest and the arrow keys' tilt), Home/Sleep/volume, each optionally only while another input is held; keys bind like buttons, and Map keys beside a stick asks for a key for each direction in turn (up, right, down, left, over a drawing of the stick) to steer it from the keyboard; keys build a look or cursor's speed up over 300 ms, so a tap nudges, and glide a centered pointer set to jump. Speeds, sensitivities and sizes have a number beside their slider that can be typed into. Add binding says what each kind is for, a binding's settings open with that line, rarely changed ones (its area, showing it on screen, only while holding) fold under More options, which lists any set while closed, and every setting and choice explains itself on hover. Spots show on the screen (optional, off in a new preset; a pointer's bubble always, in the colours inverted from the game under it) and are dragged into place in Edit layout, while the controller's motion still reaches the game. Controllers come through SDL2 loaded at run time (the Windows build's SDL2.dll, Debian 11's in the AppImage, Homebrew's in PrismOcean.app, which is sdl2-compat with SDL 3 beside it, the system's first on Linux, sdl2-compat on Fedora). PrismOcean sets no SDL_JOYSTICK_HIDAPI_PS4_RUMBLE: sdl2-compat maps it to SDL 3's enhanced reports, and its "0" left Switch and PlayStation controllers with no motion; sensors a driver adds after the controller opens are picked up within a second; without it keyboard bindings still work. On Linux, a Switch or PlayStation controller whose motion sensors the system won't let PrismOcean open (their /dev/hidraw node, or the kernel driver's IMU device, root-only without Steam's udev rules) says so on its card, with Allow access, which installs one rule file, `/etc/udev/rules.d/70-prismocean-controllers.rules` (`uaccess` for Nintendo and Sony controllers, as Steam's rules), through pkexec, and a ? that explains it and shows the commands to do or undo it by hand. `PRISMOCEAN_VIRTUAL_PAD=FILE` attaches a virtual controller driven by a JSON file (with optional accelerometer and gyroscope readings, and `"blocked": true` to stand in for motion Linux won't let through), for testing; `logs/controllers.log` notes whether a Motion binding's motion is sent, and if not, why. Checked: unlocking the lock screen with the pointer and a trigger, Home from the guide button, and steering Doodle Jump with the stick's tilt. Not yet on a real controller with motion sensors |
| Guest networking (Settings > Network), like Android's (docs/NETWORK.md) | Done (Linux): off by default; Direct internet or the Wayback Machine at a chosen day, LAN opt-in, every change live (turning networking on included) and a Current session card. The worker makes the device's proxy (`<data>/network/<record>`) and installs its CA and Wi-Fi proxy through the guest tools. Checked on an iPod touch 2G 4.2.1: setup Ready at about 30 s, Safari loads Google directly, Yahoo as archived on 9 September 2009, then (live) 1 March 2000, then live again directly. `prismocean run --network direct|archive[:yyyyMMdd] [--lan]` for headless tests. Windows works too (AF_UNIX forward), checked by the user with Wayback and direct internet. macOS (keychain roots) unchecked |
| iPads at real size (Settings > Display > iPad size), for toys and pieces used on the screen | Done (Linux, Xvfb): the display's density is measured once against a bank card's outline or ruler marks drawn upright at the draft density (drag the bottom handle, one-pixel steps, pixels per inch, or the display's diagonal) and saved in physical pixels per mm with the monitor's size, so system scaling and app zoom need no new measure and another display gets a warning. The device view and full screen then draw any iPad at that size: the drawn iPad when it fits whole, else cropped around a centred screen; touches still map to the whole screen. Checked at 96 ppi: the screen is 745 × 559 points, the 80 mm ruler 302; a tap on Messages at the cropped top edge opened it. Not yet on Windows or with a real toy. Idea and first implementation by Rayly Retro |
| Open source licenses (Settings > About), like the Android licence dialog | Done: lists `resources/licenses/<group>/manifest.json` (frontend, engine, firmware, usb) and shows a file once its SHA-256 matches. `stage-notices.py --package prismocean` stages the app's crate notices |
| Packaging | `scripts/release/build-desktop-linux.sh` builds the app and firmwarekit in Debian 11 (they need glibc 2.30; the engine 2.30), and `scripts/release/package-desktop.py` assembles the Linux or Windows folder (plus a zip, Windows' single `.exe` with `--onefile`, or with `--appimage` an AppImage sealed by the release pipeline's sealer) or the macOS PrismOcean.app, each with every component's notices. Checked: the AppImage prepares an iPod touch 2G 3.1.3 and boots it; PrismOcean.app prepares and runs devices with only its bundled resources; the Windows folder runs under Wine. `scripts/build-release.sh VERSION` publishes these: its `desktop` step builds the Linux AppImage and the Windows `.exe` from the release's own engine and USB pieces (it needs the engine's Windows DLL relink, on qemu-ios dev/desktop), and its `macos` step builds PrismOcean.app on the Mac. `macOS/build-engine.py --ffmpeg-archive` builds the minimal FFmpeg (decoders plus the AAC encoder) the Windows build uses instead of linking Homebrew's (PrismOcean.app 102 MB to 73 MB; checked: the iPod touch 4G boots to its lock screen). Still to do: a notarized Mac build (needs a Developer ID) |
| `firmwarekit` in Rust (`crates/prismocean-firmware`; Windows prep, no Swift toolchain) | Done for every board recipe: K48 family (iPad 1, iPod touch 3G/4G, iPhone 3GS/4), iPod touch 2G and iPhone OS 1.x (iPod touch 1G, original iPhone). Checked against the Swift tool: identity, kboot, NOR, iBoot and GID blobs byte-identical; every fit check, the guest package and activation records equal; the volumes equal file for file except binary plists' object order. 1.x now prepares on Linux (Swift needed a Mac) and boots to SpringBoard; the iPod touch 2G's 4.x keybag boot and sibling keybag ramdisks work. The same inputs give a byte-identical device on Linux, macOS and Windows (Wine). `scripts/build.sh firmwarekit-android` builds it for the APK; on a Poco F3 it prepared the iPod touch 2G 3.1.3 in 32 s with the APK's engine, byte-identical to the Linux run (NAND, NOR, boot files; the lock differs only in its timestamp and input paths). Through the APK's UI on the Poco (2026-10-26): iPod touch 2G 3.1.3 in 30 s and iPod touch 4G 6.1.6 in 131 s (keybag boot 19 s, first start 79 s), both start to the lock screen. The Mac prepares too, with an engine built from source. The APK bundles this firmwarekit; the Swift one is gone |
| Rust tcp_usb host replacing usbmuxd-qemu | Later |
