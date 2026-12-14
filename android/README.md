# Horizon for Android

A `NativeActivity` APK whose native library is the Rust game
(`crates/horizon-game`, built as `libhorizon_game.so`).

## Requirements

- JDK 21
- Android SDK platform 35, build-tools 35.0.0
- Android NDK 27.2.12479018
- Rust targets `aarch64-linux-android` and `x86_64-linux-android`
- `cargo-ndk`

The Gradle wrapper is checked in, so no separate Gradle install is needed.

## Build

```sh
export ANDROID_HOME="$HOME/Android/sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"

cargo ndk -t arm64-v8a -t x86_64 -o android/app/src/main/jniLibs \
  build --release -p horizon-game --no-default-features

cd android && ./gradlew assembleDebug assembleRelease
```

APKs land in `android/app/build/outputs/apk/{debug,release}/`.

## Signing

`assembleRelease` signs only when a keystore is given:

```sh
export HORIZON_KEYSTORE=/path/outside/the/repo/horizon.jks
# These come from your shell or CI secrets, never from the repository:
export HORIZON_KEYSTORE_PASSWORD
export HORIZON_KEY_ALIAS
export HORIZON_KEY_PASSWORD
```

The CI workflow reads the same values from repository secrets and decodes the
keystore from `ANDROID_KEYSTORE_BASE64`.

## Status

The APK builds for both ABIs and the release signature verifies with
`apksigner`. It has not booted: the emulator’s gfxstream/Vulkan initialization
hangs in this environment, so runtime behavior on Android is unverified.
