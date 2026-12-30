# Android Build Status

**Date:** 2026-12-30  
**Branch:** stable

## ✅ Completed

### Build
- **Library:** `libhorizon_game.so` (158MB) for x86_64-linux-android
- **APK:** `app-debug.apk` (61MB) for x86_64
- **Build time:** ~24 minutes (release profile, incremental disabled)

### Fixes Applied
1. **libc dependency:** Added to `crates/horizon-client/Cargo.toml` for Android target
2. **Exit crash fix:** Replaced `std::process::exit()` with `std::process::abort()` on Android
   - Root cause: `std::process::exit()` triggers `__cxa_finalize` which destroys ART runtime mutexes while still held
   - Fix: `abort()` terminates immediately without running destructors or atexit handlers
   - Trade-off: Exit code is lost, but process terminates cleanly on error paths

## ⚠️ Known Limitations

### Testing
- **No device/emulator available** in this environment
- Library and APK build successfully but cannot be tested on actual Android hardware
- The mutex destruction crash fix is implemented but unverified on device

### Architecture
- Only x86_64 built (emulator architecture)
- arm64-v8a not built (would require additional 24-minute build)

## 📋 Next Steps (Blocked)

1. **Device testing:** Install APK on Android device or emulator
2. **Verify fix:** Confirm the abort() fix prevents the mutex destruction crash
3. **Touch controls:** Implement mobile UI and touch input handling
4. **SAF import:** Add Storage Access Framework for world import/export
5. **arm64 build:** Build for arm64-v8a (real devices)

## 🔧 Build Commands

```bash
# Build library
cd /nas/Temp/repos/horizon-stable
ANDROID_HOME="$HOME/Android/sdk" \
ANDROID_NDK_HOME="$HOME/Android/sdk/ndk/27.2.12479018" \
CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 \
cargo ndk -t x86_64 -o android/app/src/main/jniLibs build --release -p horizon-game --no-default-features

# Build APK
cd android
./gradlew assembleDebug
```

## 📦 Artifacts

- Library: `android/app/src/main/jniLibs/x86_64/libhorizon_game.so` (158MB)
- APK: `android/app/build/outputs/apk/debug/app-debug.apk` (61MB)
