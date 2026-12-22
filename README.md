# f4lk-wm

**Created by f4lkN Studios.**

A lightweight Rust tiling desktop project built around Niri, with a native Kotlin Android launcher and a graphite-and-cyan Grayman theme inspired by *Serial Experiments Lain*.


## Repository security

- [Security policy and private vulnerability reporting](SECURITY.md)
- [Dependabot](.github/dependabot.yml) checks Cargo, Gradle and GitHub Actions dependencies weekly.
- [CodeQL workflow](.github/workflows/codeql.yml) scans Rust and Kotlin code on pushes, pull requests and a weekly schedule.
- [CODEOWNERS](.github/CODEOWNERS) and a pull-request checklist are included.

Branch protection is configured separately in GitHub repository settings. Until the `main` branch rules are enabled, direct pushes and force-pushes may still be possible. See the repository Settings → Rules → Rulesets (or Branches) and protect `main` with pull requests, required CI checks, conversation resolution, and disabled force-push/deletion.


## Project status

Development is on [feat/android-launcher](https://github.com/j4s3ph4/f4lk-wm/tree/feat/android-launcher). The current alpha target is **v0.2.0-alpha.1**. The implementation is in [draft PR #3](https://github.com/j4s3ph4/f4lk-wm/pull/3), based on [Niri foundation PR #2](https://github.com/j4s3ph4/f4lk-wm/pull/2). This main-branch README is a landing page; it does not mean the implementation has been merged.

- Rust: portable layout core and CLI.
- Linux: pinned Niri compositor and Grayman configuration; Void session testing remains pending.
- Android: HOME launcher with search, favorites, recent launches, wallpaper and four themes.
- Windows and macOS: Rust core only, not native compositors.
- Smithay backend: experimental scaffold, not a usable compositor.

## Install and build

Clone the development branch with its pinned Niri submodule:

```sh
git clone --branch feat/android-launcher --recurse-submodules https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm
```

### Void Linux

Install the native build dependencies in the [Void guide](https://github.com/j4s3ph4/f4lk-wm/blob/feat/android-launcher/docs/VOID-LINUX.md), then:

```sh
cargo test --locked --all-targets
cargo build --locked --release
sh scripts/build-niri.sh
```

Review `scripts/install-grayman-config.sh` before running it. Keep XFCE and your existing login session available. Test Niri separately before changing your default session. The guide includes configuration backup and rollback steps.

### Android ARM64 and x86_64

Android 8.0 (API 26) or newer. The Kotlin launcher is architecture-neutral. For local builds, install JDK 17, Android SDK 35 and Gradle 8.9:

```sh
cd android-launcher
gradle --no-daemon lintDebug assembleDebug assembleRelease
```

The debug APK is at `app/build/outputs/apk/debug/app-debug.apk`. The release APK is unsigned and requires an owner-controlled signing key before installation. Debug builds are for testing only.

```sh
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Select the launcher under Android Settings → Apps → Default apps → Home app. To roll back, select your original launcher. Do not remove the stock launcher. A differently signed APK cannot normally update the existing installation.

### Windows and macOS

Install stable Rust and Cargo, then run `cargo build --locked --release`. The binary is in `target/release/`. This is the portable CLI only.

## Packages and verification

[Packaging workflow](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/package-alpha.yml) · [Actions](https://github.com/j4s3ph4/f4lk-wm/actions)

Successful workflow runs provide temporary platform-specific core archives and a universal Android debug/unsigned-release APK bundle. GitHub sign-in may be required. Linux CI archives are not Void-native Niri installers. No signed public release is claimed here.

Before publishing: verify CI for the exact commit, test Void and Android on target hardware, verify Android release signatures, include checksums and license/source notices, and test rollback.

## Documentation

- [Full development README](https://github.com/j4s3ph4/f4lk-wm/blob/feat/android-launcher/README.md)
- [Void Linux guide](https://github.com/j4s3ph4/f4lk-wm/blob/feat/android-launcher/docs/VOID-LINUX.md)
- [Android launcher guide](https://github.com/j4s3ph4/f4lk-wm/blob/feat/android-launcher/android-launcher/README.md)
- [Niri foundation](https://github.com/j4s3ph4/f4lk-wm/blob/feat/android-launcher/docs/NIRI-FOUNDATION.md)

## License

f4lk-wm is GPL-3.0-only. Niri and dependencies retain their own licenses. See the development branch for license notices and source distribution requirements.
