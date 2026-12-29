//! Platform-specific startup and window setup.
//!
//! Android keeps its custom WebView shell page and black splash behaviour.
//! Windows (and other non-Android targets) use the desktop or web launcher.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::launch;

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::launch;
