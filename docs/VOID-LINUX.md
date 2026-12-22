# Void Linux build and XFCE-safe testing

This guide targets Void Linux on x86-64 or ARM64. It builds the pinned upstream Niri source from the f4lk-wm branch without replacing XFCE or changing the display manager.

## 1. Install build dependencies

The package names below follow the current Void Linux `niri` package template. Check availability on your repository mirror before installing; package availability can differ by architecture and repository configuration.

```sh
sudo xbps-install -S
sudo xbps-install -S base-devel git pkg-config clang19-devel \
  eudev-libudev-devel libxkbcommon-devel libinput-devel libgbm-devel \
  libdisplay-info-devel pipewire-devel pango-devel libseat-devel \
  gdk-pixbuf-devel graphene-devel gtk4-devel libadwaita-devel wayland
```

Install a current stable Rust toolchain with rustup if Cargo is not already available:

```sh
rustc --version
cargo --version
```

Niri's build also depends on system graphics/input libraries and the selected feature set. Consult the [pinned upstream build instructions](https://github.com/niri-wm/niri/blob/v26.04/README.md) if pkg-config reports a missing library.

## 2. Clone and build f4lk-wm

```sh
git clone --branch feat/android-launcher --recurse-submodules https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm
git submodule status -- vendor/niri
sh scripts/build-niri.sh
```

The script verifies Niri commit `8ed0da44d974c32c6877d2f4630c314da0717ecb` before building. The expected output is:

```text
vendor/niri/target/release/niri
```

This is the upstream Niri executable built from the pinned source. It is not yet a fully integrated f4lk-wm-branded session.

## 3. Install the Grayman profile safely

After building Niri, install the profile with:

```sh
sh scripts/install-grayman-config.sh
```

The installer:
- Copies the profile to `~/.config/niri/f4lk-wm/grayman-layout.kdl`.
- Adds a Niri 26.04 `include` line to your main config, preserving existing settings.
- Refuses to overwrite a conflicting profile or follow a symlinked main config.
- Creates a one-time backup at `config.kdl.f4lk-backup` before replacing the main config.
- Runs `niri validate` when Niri is installed and leaves the existing main config untouched if validation fails.

If Niri is not in PATH yet, the installer tells you how to validate after building. The Grayman fragment uses Niri's supported top-level include mechanism; see the [upstream include documentation](https://github.com/niri-wm/niri/wiki/Configuration%3A-Include).

To roll back the configuration, restore the backup:

```sh
cp -p ~/.config/niri/config.kdl.f4lk-backup ~/.config/niri/config.kdl
```

Do not overwrite a working configuration blindly.

## 4. Keep XFCE as the recovery desktop

- Do not remove XFCE, LightDM, or your current display-manager configuration.
- Do not replace system binaries in `/usr/bin`.
- Do not enable a new login session until the Niri binary and configuration have been tested.
- Keep a TTY login available so you can recover if a graphical session fails.
- Prefer a separate test user or nested compositor session before testing on your daily account.
- Keep a copy of the previous Niri/XFCE configuration before changing session files.

Niri is a compositor, not a complete desktop environment. A usable session also needs a terminal, launcher, panel or shell if desired, notification daemon, portal implementation, audio/network applets, and other desktop services. Install only the components you actually use.

## 5. Compatibility checks

- Test native Wayland applications first.
- Test X11 applications through XWayland only after the required XWayland components are installed and configured.
- Test GTK 3 and GTK 4 applications separately; the toolkit version alone does not guarantee every application behaves identically.
- Verify screen capture and portal permissions explicitly.
- Confirm keyboard layout, pointer/touchpad behavior, multi-monitor handling, suspend/resume, and session logout.
- Do not claim a feature is supported until it has been tested on the target Void release and hardware.

## 6. Rollback

Because this guide does not install or overwrite system session files, the initial build is reversible: remove the cloned f4lk-wm directory and retain your existing XFCE login session. If a later packaging step adds a separate session entry, remove only that entry and its package; never delete XFCE or the display manager as part of rollback.

## Package reference

The Void Linux package template for Niri lists the relevant build dependencies and package integration:

https://github.com/void-linux/void-packages/blob/master/srcpkgs/niri/template

The package template is maintained by Void Linux contributors and may change independently of this project.
