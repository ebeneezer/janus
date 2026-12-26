// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[cfg(not(target_os = "android"))]
pub(super) fn path() -> PathBuf {
	std::env::var_os("JANUSD_CONFIG")
		.unwrap_or_else(|| "/etc/janusd.toml".into())
		.into()
}
#[cfg(target_os = "android")]
pub(super) fn path() -> PathBuf {
	CONFIG.get().cloned().expect("private app path initialized")
}
#[cfg(target_os = "android")]
pub(crate) static CONFIG: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
