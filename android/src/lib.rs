// SPDX-License-Identifier: GPL-3.0-or-later
//! NativeActivity entry point and host-side update tests.
pub mod ota;

#[cfg(target_os = "android")]
include!("../../janusd/src/main.rs");

#[cfg(target_os = "android")]
mod mobile;

#[cfg(any(test, target_os = "android"))]
mod device;

#[cfg(target_os = "android")]
mod window;

#[cfg(target_os = "android")]
mod network;

#[cfg(any(test, target_os = "android"))]
mod session;

#[cfg(test)]
mod tests;

#[cfg(target_os = "android")]
mod update;

#[cfg(target_os = "android")]
mod photo;

#[cfg(all(test, not(target_os = "android")))]
#[path = "photo/decode.rs"]
mod decode;

#[cfg(all(test, not(target_os = "android")))]
#[path = "photo/permission/policy.rs"]
mod camera_policy;

#[cfg(all(test, not(target_os = "android")))]
#[path = "photo/compact.rs"]
mod compact;
