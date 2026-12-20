# f4lk-wm

**A lightweight, Niri-based Linux desktop project with a native Android launcher.**

Created by **f4lkN Studios**. A graphite-and-cyan Grayman interface inspired by terminal culture and *Serial Experiments Lain*.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg?branch=feat%2Fandroid-launcher)](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

## Status — v0.2.0-alpha.1

Early alpha, not a production release. The cross-platform build, Android APK build and pinned Niri build passed in [CI](https://github.com/j4s3ph4/f4lk-wm/actions/runs/50000198991). A successful build is not a hardware compatibility certification.

- Rust layout core: implemented and tested.
- Niri: pinned upstream compositor with a Grayman configuration profile.
- Android: Kotlin HOME launcher with search, favorites, recent launches, wallpaper and four themes.
- Void Linux: user-level configuration and build scripts; full session, GTK and XWayland runtime validation pending.
- Android: debug installation reported successful; latest UI and default-home behavior still require device testing.
- Signed production APKs and packaged Void releases are not yet published.

The experimental Smithay backend is a scaffold, not a usable compositor. Niri handles compositor duties.

## Download and test Android

1. Open the [successful build](https://github.com/j4s3ph4/f4lk-wm/actions/runs/50000198991).
2. Download the **f4lk-launcher-apks** artifact (GitHub sign-in may be required).
3. Extract the archive and install **app-debug.apk** for testing. Do not install the unsigned release APK directly.

The launcher requires Android 8.0 (API 26) or newer. The Kotlin APK is architecture-neutral: the same APK supports ARM64 and x86_64. No separate native libraries are bundled. Debug builds use a debug signing certificate; production updates require a consistent private release key.

With ADB available:
```sh
adb install -r app-debug.apk
```

Choose the launcher in Android Settings → Apps → Default apps → Home app. Keep your original launcher installed. To roll back, select the original home app in the same settings. Menu names vary by device.

### Launcher controls

- Search installed launchable apps; tap to open.
- Long-press an app to manage Favorites.
- Recent shows up to eight locally launched apps; long-press to remove an entry. This is not Android's system Recents screen.
- Use WALLPAPER to select an image; long-press to reset it.
- Switch between Grayman, OLED, Frost and Amber themes.
- Back clears an active search; otherwise Android handles navigation.

See [Android launcher documentation](android-launcher/README.md) for details.

## Linux build

Install Git, stable Rust/Cargo and the native dependencies described in [Niri's documentation](https://github.com/niri-wm/niri). On Void Linux, follow the [Void build guide](docs/VOID-LINUX.md); keep XFCE available as a fallback.

```sh
git clone --recursive https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
sh scripts/build-niri.sh
```

For an existing checkout, initialize submodules with `git submodule update --init --recursive`. The Niri source is pinned to `8ed0da44d974c32c6877d2f4630c314da0717ecb`. The build script checks the pin. Review `scripts/install-grayman-config.sh` before running it; it installs the profile in the user configuration with backup support. Do not replace your working login session until a separate Niri session has been tested.

## Android build

Requirements: JDK 17, Android SDK 35 and Gradle 8.9.

```sh
cd android-launcher
gradle --no-daemon assembleDebug assembleRelease
```

Outputs:
- `app/build/outputs/apk/debug/app-debug.apk` — debug signed, testing only.
- `app/build/outputs/apk/release/app-release-unsigned.apk` — unsigned, not directly installable.

Release signing requires a protected owner-controlled key. Never commit signing keys or passwords. A debug-signed installation cannot normally be updated with a differently signed release APK; uninstalling may erase launcher settings.

## Platform scope

| Platform | Scope |
|---|---|
| Void Linux x86_64 | Niri desktop target; runtime validation pending |
| Linux ARM64 | Build target; hardware support depends on upstream and drivers |
| Android ARM64 / x86_64 | Native Kotlin launcher, API 26+ |
| Windows / macOS | Portable Rust core only; no native compositor |
| GTK / XWayland | Compatibility targets; runtime tests pending |

## Release gates

Before publishing a signed alpha, verify the same commit passes CI, test the Void session and rollback, test Android on ARM64 and x86_64, verify the release signature and version, and publish checksums and license notices. Keep debug artifacts separate from signed releases. See [Niri foundation](docs/NIRI-FOUNDATION.md) and [Void testing](docs/VOID-LINUX.md).

## Architecture

```text
f4lk-wm
├── Rust core           portable layout and geometry
├── Niri submodule      Linux Wayland compositor
├── Grayman profile     desktop configuration
├── Android launcher    Kotlin HOME app
└── backend             experimental Smithay scaffold
```

## Privacy and licensing

The launcher does not request Internet, accessibility or device-admin access. Favorites, recent launches and theme choices are stored locally. Wallpaper selection uses the Android image picker. No analytics or ads are included.

f4lk-wm is GPL-3.0-only. Niri and dependencies retain their own licenses. Preserve upstream notices and meet applicable source-distribution obligations when distributing binaries. See [LICENSE](LICENSE) and [SECURITY.md](SECURITY.md).

## Documentation

- [Niri foundation](docs/NIRI-FOUNDATION.md)
- [Void Linux testing](docs/VOID-LINUX.md)
- [Android launcher](android-launcher/README.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [GTK compatibility](docs/GTK-COMPATIBILITY.md)
- [Architecture](docs/HYBRID-DESIGN.md)
- [Experimental backend](backend/README.md)

## Contributing

Report reproducible issues with platform, version and steps. Do not include private logs or credentials.

---

**Created by f4lkN Studios.**
