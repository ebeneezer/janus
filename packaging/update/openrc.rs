// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, service::same};
use std::{path::Path, process::Command, time::Duration};
pub(super) fn restart(live: &Path) -> Result<()> {
	let rc = |action: &str| Command::new("/sbin/rc-service").args(["janusd", action]).status();
	let activation = if std::env::args().nth(1).as_deref() == Some("--install-updates") {
		"activate_release"
	} else {
		"restart"
	};
	if !rc(activation)?.success() {
		return Err("OpenRC restart failed".into());
	}
	std::thread::sleep(Duration::from_secs(5));
	if rc("status")?.success() {
		for entry in std::fs::read_dir("/proc")? {
			let entry = entry?;
			if let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>()
				&& pid > 1
				&& pid != std::process::id()
				&& same(live, &entry.path().join("exe")).unwrap_or(false)
				&& std::fs::read(entry.path().join("cmdline")).is_ok_and(|b| {
					!b.split(|c| *c == 0)
						.any(|arg| arg == b"--update" || arg == b"--install-updates")
				}) {
				return Ok(());
			}
		}
	}
	Err("OpenRC startup failed".into())
}
