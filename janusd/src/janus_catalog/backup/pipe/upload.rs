// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, archive, buffer};
use std::{
	io::BufRead,
	path::Path,
	process::{Command, Stdio},
};

pub(super) fn prepare(path: &Path, device: &str, series: &str, c: &Server, v2: bool) -> Result<Command> {
	let mut cmd = archive::command(c.storage.cache.as_deref())?;
	cmd.arg("import-tar")
		.arg(format!("--lock-wait={}", c.backup.lock_seconds))
		.args(["-C", &c.backup.spec(), "--comment", &format!("janus-v1:{device}")]);
	if v2 {
		cmd.arg("-r").arg(path).arg(series);
	} else {
		let mut dest = path.as_os_str().to_owned();
		dest.push("::");
		dest.push(format!(
			"janus-{device}-{}",
			chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S%.9fZ")
		));
		cmd.arg("--checkpoint-interval=0").arg(dest);
	}
	cmd.arg("-").stdin(Stdio::piped()).stdout(Stdio::null());
	Ok(cmd)
}

// EOF alone is a valid tar ending. On bad input terminate Borg before closing stdin.
pub(super) fn commit(cmd: Command, mut input: impl BufRead, idle: std::time::Duration) -> Result<(u64, u64)> {
	let rt = tokio::runtime::Handle::current();
	let mut child = janusd::janus_borg::BorgChild::spawn(cmd.into())?;
	let stdin = child.take_stdin().ok_or("no input")?;
	#[cfg(target_os = "linux")]
	let large = super::capacity::grow(&stdin);
	#[cfg(not(target_os = "linux"))]
	let large = false;
	let mut pipe = super::writer::Input { stdin, idle, rt: &rt };
	let mut cancelled = None;
	let result = buffer::send(&mut input, &mut pipe, large, || {
		cancelled = Some(rt.block_on(child.cancel()));
	});
	if result.is_err() {
		cancelled.unwrap_or_else(|| rt.block_on(child.cancel()))?;
		return result;
	}
	drop(pipe);
	if !rt.block_on(child.finish())?.success() {
		return Err("Borg import failed".into());
	}
	result
}
