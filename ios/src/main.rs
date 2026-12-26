// SPDX-License-Identifier: GPL-3.0-or-later
//! iOS scene host for the Android-led Janus client.
#![cfg_attr(target_os = "ios", no_main)]

#[cfg(any(test, target_os = "ios"))]
include!("../../janusd/src/main.rs");

#[cfg(target_os = "ios")]
#[path = "../../mobile/local.rs"]
mod local;
#[cfg(target_os = "ios")]
mod scene;
#[cfg(target_os = "ios")]
mod startup;
#[cfg(target_os = "ios")]
mod view;

#[cfg(any(test, target_os = "ios"))]
#[path = "../../android/src/session.rs"]
mod session;

#[cfg(any(test, target_os = "ios"))]
mod photo;

#[cfg(test)]
mod invitation;
#[cfg(test)]
mod preview;

#[cfg(not(any(test, target_os = "ios")))]
fn main() {
	eprintln!("Build janus-ios for an iOS device or simulator.");
	std::process::exit(1);
}
