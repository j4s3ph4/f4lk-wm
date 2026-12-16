# f4lk-wm Android Launcher

A native Kotlin Android home-screen launcher companion to f4lk-wm. Version 0.2 adds user-selectable wallpapers and persistent color themes while retaining the searchable app list and local favorites.

## Features

- Declares the Android HOME and DEFAULT intent categories so Android can offer it as the default home app.
- Lists launchable applications and opens them through Android's package manager.
- Filters the app list as you type.
- Long-press an app row to add or remove it from Favorites.
- Shows favorite app icons and names in a horizontally scrollable shortcut strip.
- Long-press a favorite shortcut to remove it.
- Persists favorites locally in app-private preferences.
- Refreshes the installed-app list when the launcher resumes.
- Back clears an active search using AndroidX's modern back dispatcher; with no active search, Android handles normal Home/Back navigation.
- Shows up to eight recently launched apps in a horizontal Recent section; tapping reopens an app and long-pressing removes it from the local list.
- Recent app history is stored locally in app-private preferences; it is not a system-wide task/Recents API.
- Handles system window insets on modern Android versions.
- Choose a wallpaper from the device's image picker; the selected image URI is stored locally with persistable read access.
- Long-press the WALLPAPER control to clear the custom image and return to the solid theme background.
- Switch between Grayman, OLED, Frost, and Amber palettes; the selected theme survives launcher restarts.
- Wallpaper decoding is downsampled to screen dimensions and rendered with reduced opacity to preserve text contrast.
- No Internet permission, analytics, ads, accessibility service, background service, or device-admin capability.

## Architecture compatibility

The launcher is written in Kotlin and contains no bundled native shared libraries or NDK code. Android therefore packages it as an architecture-neutral APK: the same APK can install on supported ARM devices (armeabi-v7a, arm64-v8a) and x86 devices (x86, x86_64), provided the device runs Android 8.0/API 26 or newer. No separate ARM/x64 APK split is needed. Re-check this if native dependencies are introduced later.

## Build

Requirements: JDK 17, Android SDK Platform 35, Android Build Tools, and Gradle 8.9 or a compatible Gradle 8.x installation.

From this directory:

```sh
gradle --no-daemon assembleDebug assembleRelease
```

The APKs are written to:

```text
app/build/outputs/apk/debug/app-debug.apk
app/build/outputs/apk/release/app-release-unsigned.apk
```

The debug APK is automatically signed with Android's debug key and is intended for testing. The release variant is unsigned by default. Do not distribute it as an installable release until it has been signed with your own protected release key.

Install with:

```sh
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Then choose **f4lk launcher** in Android Settings → Apps → Default apps → Home app (the exact menu label varies by device). To return to the previous launcher, use the same Android setting and select the manufacturer's launcher.

## Build pipeline

GitHub Actions builds both APK variants and uploads them as the f4lk-launcher-apks workflow artifact. Open the repository's Actions page, select the latest successful Cross-platform Build run for the feat/android-launcher branch, and download the artifact.

The debug APK is signed with the temporary Android debug certificate and is for testing only. The release APK is unsigned. A production/release-signed APK requires a private signing key stored outside the repository (for example, in protected CI secrets). Never commit keystores or passwords. Android updates must continue to use the same signing identity.

## Notes

- Launcher version: 0.2.0-alpha.1.
- Minimum Android version: 8.0 (API 26).
- Compile SDK / target SDK: 35.
- Uses AndroidX Core for window inset compatibility.
- Android's package-visibility rules are handled with a launcher-intent query in the manifest.
- The app does not request the ability to change system settings or replace the system status/navigation bars.
- This is an early alpha. The debug APK has been reported as successfully installed on a physical Android device; default-home selection, wallpaper picker and persisted URI access, theme persistence, app launching, favorites persistence, rotation, and device-specific layout still need explicit runtime checks. Test before setting it as the permanent default home app, and keep the manufacturer's launcher installed as a fallback.

## Branding and license

Built by **f4lkN Studios** as part of f4lk-wm. The repository's GPL-3.0-only license applies; see the root LICENSE.