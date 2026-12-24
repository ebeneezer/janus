// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result};
use std::{fs::File, process::Stdio};
use tokio::process::Command;
pub(super) fn borg(work: &Path) -> Result<Command> {
	let mut cmd = Command::new("borg");
	cmd.env("BORG_BASE_DIR", work)
		.current_dir(work)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.kill_on_drop(true);
	let pass = crate::janus_catalog::credential("borg-pass")?;
	if pass.is_file() {
		cmd.env_remove("BORG_PASSPHRASE")
			.env_remove("BORG_PASSCOMMAND")
			.env("BORG_PASSPHRASE_FD", "0")
			.stdin(File::open(pass)?);
	}
	Ok(cmd)
}

/// Validate the version emitted by the same process that produced the inventory.
pub(super) async fn read(child: &mut tokio::process::Child) -> Result<Vec<u8>> {
	use tokio::io::AsyncReadExt;
	let mut out = child.stdout.take().ok_or("Borg failed")?.take(128 << 20);
	let mut err = child.stderr.take().ok_or("Borg failed")?.take(65536);
	let (mut list, mut info) = (Vec::new(), Vec::new());
	tokio::try_join!(out.read_to_end(&mut list), err.read_to_end(&mut info))?;
	if out.limit() == 0 || err.limit() == 0 || !child.wait().await?.success() {
		return Err("Borg failed".into());
	}
	if !supported(&info) {
		return Err("incompatible Borg".into());
	}
	Ok(list)
}

fn supported(info: &[u8]) -> bool {
	let Some(version) = std::str::from_utf8(info)
		.ok()
		.and_then(|s| s.lines().find_map(|line| line.strip_prefix("borgbackup version ")))
	else {
		return false;
	};
	use janusd::janus_borg::{BorgSeries, series_from_version_string};
	series_from_version_string(&format!("borg {version}")) == Some(BorgSeries::V1_4)
}

#[test]
fn version_from_inventory() {
	assert!(supported(b"borgbackup version 1.4.0\n"));
	assert!(!supported(b"borgbackup version 2.0.0b25\n"));
	assert!(!supported(b"borgbackup version 1.4."));
	assert!(!supported(b""));
}
