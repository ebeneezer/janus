// SPDX-License-Identifier: GPL-3.0-or-later
//! The local installer never needs the daemon's multi-thread worker pool.
use crate::BoxError;
pub(super) fn launch() -> Result<(), BoxError> {
	#[cfg(all(
		target_os = "linux",
		target_arch = "x86_64",
		any(target_env = "gnu", target_env = "musl")
	))]
	if std::env::args().skip(1).eq(["--install-updates"]) {
		let log = crate::janus_log::Log::start();
		let result = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()?
			.block_on(crate::janus_release::update::listen());
		drop(log);
		return result;
	}
	super::run()
}
