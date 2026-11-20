# MOTE Android Setup & Build Guide (v1.0.0)

## Prerequisites

- **Node.js** & **npm**
- **Rust** stable toolchain with Android targets (`aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android`)
- **Android Studio / SDK / NDK** and Java JDK (`JAVA_HOME` / `ANDROID_HOME` configured)
- Follow the [Tauri v2 Android Prerequisites](https://v2.tauri.app/start/prerequisites/) for toolchain versions.

## Manifest & Wrapper Script

Use `npm run tauri` (executed via [scripts/tauri.mjs](scripts/tauri.mjs)) for Tauri Android commands so debug-only `INTERNET` permission and release keystore discovery stay configured consistently without adding `INTERNET` to release APKs.

## Build & Run Commands

```powershell
# Browser frontend preview
npm install
npm run dev

# Frontend type-check & production dist/
npm run build

# Development app on attached Android device/emulator
npm run tauri android dev

# Debug universal APK (ARM64 Rust target)
npm run tauri android build -- --debug --apk --target aarch64

# Release signed APKs / AAB
npm run tauri android build -- --apk
npm run tauri android build -- --apk --split-per-abi --target aarch64
npm run tauri android build -- --aab
```

### Android Kotlin & Resource Compile Check

To compile Android Kotlin code and verify XML resources directly without rebuilding native Rust libraries:

```powershell
.\src-tauri\gen\android\gradlew.bat -p src-tauri\gen\android :app:compileArm64DebugKotlin
```

## Release Signing

`app/build.gradle.kts` configures release signing (`moteRelease`) from any of these locations:

1. `src-tauri/signing/keystore.properties` (kept excluded from Git)
2. `src-tauri/gen/android/mote.local.properties` (`mote.android.signingProperties=...`, excluded from Git)
3. `MOTE_ANDROID_SIGNING_PROPERTIES` Gradle property or environment variable
4. `%LOCALAPPDATA%\MOTE\signing\keystore.properties` or `~/.mote/signing/keystore.properties`

Signing keystores and `keystore.properties` are gitignored; do not commit private key material.
