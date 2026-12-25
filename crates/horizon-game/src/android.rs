//! Android entry point for the `NativeActivity` lifecycle.
//!
//! The `android-activity` crate (via winit's `android-native-activity` feature) provides
//! `ANativeActivity_onCreate`, which sets up the app state and then calls [`android_main`] on a
//! dedicated thread. The `#[unsafe(no_mangle)]` attribute is required so the Android runtime can
//! find this symbol by name. That attribute is an unsafe attribute and the crate root denies
//! unsafe code, so this single-purpose module carries a local allow.
#![allow(unsafe_code)]

use winit::platform::android::activity::AndroidApp;

/// Android entry point required by the `android-activity` crate (via winit's
/// `android-native-activity` feature). The `NativeActivity` calls
/// `ANativeActivity_onCreate` (provided by `android-activity`), which sets up the app state and
/// then calls this function on a dedicated thread.
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    // Store the app for the event loop to pick up.
    horizon_client::entry::set_android_app(app);
    // Run the game.
    super::main();
}