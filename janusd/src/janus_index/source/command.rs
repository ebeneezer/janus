// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result};
use std::{fs::File, process::Stdio};
use tokio::process::{Child, Command};
mod version;
pub(super) fn borg(work: &Path) -> Result<Command> {
	let mut cmd = Command::new("borg");
	cmd.kill_on_drop(true);
	cmd.env("BORG_BASE_DIR", work)
		.current_dir(work)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null());
	let pass = crate::janus_catalog::credential("borg-pass")?;
	if pass.is_file() {
		cmd.env_remove("BORG_PASSPHRASE")
			.env_remove("BORG_PASSCOMMAND")
			.env("BORG_PASSPHRASE_FD", "0")
			.stdin(File::open(pass)?);
	}
	Ok(cmd)
}

async fn bounded(pipe: impl tokio::io::AsyncRead + Unpin, limit: u64) -> Result<Vec<u8>> {
	use tokio::io::{AsyncReadExt, copy, sink};
	let mut reader = pipe.take(limit);
	let mut bytes = Vec::new();
	reader.read_to_end(&mut bytes).await?;
	if reader.limit() == 0 {
		copy(&mut reader.into_inner(), &mut sink()).await?;
		return Err("Borg failed".into());
	}
	Ok(bytes)
}

pub(super) async fn read(child: &mut Child, modern: bool) -> Result<Vec<u8>> {
	let out = child.stdout.take().ok_or("Borg failed")?;
	let err = child.stderr.take().ok_or("Borg failed")?;
	let data = bounded(out, 128 << 20);
	let (list, info, status) = tokio::join!(data, bounded(err, 65536), child.wait());
	if !status?.success() {
		return Err("Borg failed".into());
	}
	if !version::supported(&info?, modern) {
		return Err("incompatible Borg".into());
	}
	list
}
