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
