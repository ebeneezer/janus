// SPDX-License-Identifier: GPL-3.0-or-later
//! Signed ABI selection. The original v1 identifier is reserved for GNU.
pub(crate) const GNU: &[u8] = b"janusd/linux-x86_64/v1\0";
pub(crate) const MUSL: &[u8] = b"janusd/linux-x86_64-musl/v1\0";
#[cfg(all(
	target_os = "linux",
	target_arch = "x86_64",
	any(target_env = "gnu", target_env = "musl")
))]
/// ABI of the compiled program.
pub const ABI: &str = if cfg!(target_env = "musl") { "musl" } else { "gnu" };
/// Domain separator for the compiled program.
pub const TARGET: &[u8] = if cfg!(target_env = "musl") { MUSL } else { GNU };
