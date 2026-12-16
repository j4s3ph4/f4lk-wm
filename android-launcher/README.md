# f4lk-wm Android Launcher

A native Kotlin Android home-screen launcher companion to f4lk-wm. It uses a minimal Grayman graphite interface with a clock, searchable app list, and user-managed favorites.

## Features

- Declares the Android `HOME` and `DEFAULT` intent categories so Android can offer it as the default home app.
- Lists launchable applications and opens them through Android's package manager.
- Filters the app list as you type.
- Long-press an app row or favorite to add/remove it from Favorites.
- Persists favorites locally in app-private preferences.
- No Internet permission, analytics, ads, accessibility service, background service, or device-admin capability.

## Build

Requirements: JDK 17, Android SDK Platform 35, Android Build Tools, and Gradle 8.9 or a compatible Gradle 8.x installation.

From this directory:

```sh
gradle assembleDebug
```

The debug APK is written to:

```text
app/build/outputs/apk/debug/app-debug.apk
```

Install with:

```sh
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Then choose **f4lk launcher** in Android Settings → Apps → Default apps → Home app (the exact menu label varies by device).

## Notes

- Minimum Android version: 8.0 (API 26).
- Target SDK: 35.
- Android's package-visibility rules are handled with a launcher-intent query in the manifest.
- The app does not request the ability to change system settings or replace the system status/navigation bars.
- This is an early alpha. Test on the target device before setting it as the permanent default home app. Keep the manufacturer's launcher installed as a fallback.

## Branding and license

Built by **f4lkN Studios** as part of f4lk-wm. The repository's GPL-3.0-only license applies; see the root [LICENSE](../LICENSE).
