// SPDX-License-Identifier: GPL-3.0-or-later
//! Verify and activate signed GitHub releases on Linux.
#![cfg(all(
	target_os = "linux",
	target_arch = "x86_64",
	any(target_env = "gnu", target_env = "musl")
))]
#[path = "../../../packaging/update/envelope.rs"]
mod envelope;
mod packet;
pub(crate) use update::schedule;
#[path = "../../../packaging/update/platform.rs"]
pub(crate) mod platform;
#[path = "../../../packaging/update/run.rs"]
pub(crate) mod update;
