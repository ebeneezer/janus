// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Server, archive, frames};
use std::{
	io::{Read, Write},
	path::Path,
	process::{Command, Stdio},
};

pub(super) fn prepare(path: &Path, device: &str, c: &Server, v2: bool) -> Result<Command> {
	let mut cmd = archive::command(c.storage.cache.as_deref())?;
	let name = format!("janus-{device}-{}", chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S%.9fZ"));
	cmd.arg("import-tar")
		.arg(format!("--lock-wait={}", c.backup.lock_seconds))
		.args(["-C", &c.backup.spec(), "--comment", &format!("janus-v1:{device}")]);
	if v2 {
		cmd.arg("-r").arg(path).arg(name);
	} else {
		let mut dest = path.as_os_str().to_owned();
		dest.push("::");
		dest.push(name);
		cmd.arg("--checkpoint-interval=0").arg(dest);
	}
	cmd.arg("-").stdin(Stdio::piped()).stdout(Stdio::null());
	Ok(cmd)
}

// EOF alone is a valid tar ending. On bad input terminate Borg before closing stdin.
pub(super) fn commit(mut cmd: Command, mut input: impl Read) -> Result<(u64, u64)> {
	let mut child = cmd.spawn()?;
	let mut pipe = child.stdin.take().ok_or("no input")?;
	#[cfg(target_os = "linux")]
	super::capacity::grow(&pipe);
	let mut buffer = std::io::BufWriter::with_capacity(131072, &mut pipe);
	let result = frames::transfer(&mut input, &mut buffer).and_then(|counts| {
		buffer.flush()?;
		Ok(counts)
	});
	let _ = buffer.into_parts();
	if result.is_err() {
		let _ = child.kill();
		let _ = child.wait();
		return result;
	}
	drop(pipe);
	if !child.wait()?.success() {
		return Err("Borg import failed".into());
	}
	result
}
