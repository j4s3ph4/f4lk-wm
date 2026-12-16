# f4lk-wm Android Launcher

A native Kotlin Android home-screen launcher companion to f4lk-wm. It uses a minimal Grayman graphite interface with a clock, searchable app list, and user-managed favorites.

## Features

- Declares the Android `HOME` and `DEFAULT` intent categories so Android can offer it as the default home app.
- Lists launchable applications and opens them through Android's package manager.
- Filters the app list as you type.
- Long-press an app row to add or remove it from Favorites.
- Shows favorite app icons and names in a horizontally scrollable shortcut strip.
- Long-press a favorite shortcut to remove it.
- Persists favorites locally in app-private preferences.
- Refreshes the installed-app list when the launcher resumes.
- Back clears an active search instead of closing the home screen.
- Handles system window insets on modern Android versions.
- No Internet permission, analytics, ads, accessibility service, background service, or device-admin capability.

## Build

Requirements: JDK 17, Android SDK Platform 35, Android Build Tools, and Gradle 8.9 or a compatible Gradle 8.x installation.

From this directory:

```sh
gradle --no-daemon assembleDebug
```

The debug APK is written to:

```text
app/build/outputs/apk/debug/app-debug.apk
```

Install with:

```sh
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Then choose **f4lk launcher** in Android Settings → Apps → Default apps → Home app (the exact menu label varies by device). To return to the previous launcher, use the same Android setting and select the manufacturer's launcher.

## Build pipeline

GitHub Actions builds a debug APK and uploads it as the `f4lk-launcher-debug` workflow artifact. Open the repository's Actions page, select the latest **Cross-platform Build** run for the `feat/android-launcher` branch, and download the artifact after the Android job succeeds.

The debug APK is for testing. It is not a signed production release.

## Notes

- Minimum Android version: 8.0 (API 26).
- Compile SDK / target SDK: 35.
- Uses AndroidX Core for window inset compatibility.
- Android's package-visibility rules are handled with a launcher-intent query in the manifest.
- The app does not request the ability to change system settings or replace the system status/navigation bars.
- This is an early alpha. Test on the target device before setting it as the permanent default home app. Keep the manufacturer's launcher installed as a fallback.

## Branding and license

Built by **f4lkN Studios** as part of f4lk-wm. The repository's GPL-3.0-only license applies; see the root [LICENSE](../LICENSE).
