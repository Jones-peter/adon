//! Pure-Rust Android GPU host (`wgpu` + `Vello` + `Parley` + `taffy` + embedded CPython).
//!
//! `host` is 100% platform-neutral and testable on desktop hosts with offscreen
//! GPU frames, real Android density scaling, touch/fling disambiguation, safe-area
//! / IME keyboard insets, and surface destroy/recreate lifecycle simulation.
//! `jni_bridge` binds Android's `ANativeWindow`, `Choreographer`, `MotionEvent`,
//! and `WindowInsets` directly into [`host::AndroidEngineHost`].

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod host;
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
pub mod jni_bridge;

pub use host::{
    AndroidAppBundle, AndroidEngineHost, AndroidHostAction, SafeAreaInsets, ScrollMomentum, TouchAction,
    TouchGestureState,
};
