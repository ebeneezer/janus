// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result, env, fs};
use std::os::unix::fs::MetadataExt;

pub(super) fn check(path: &Path, identity: &Path) -> Result<fs::File> {
	let uid = fs::metadata("/proc/self")?.uid();
	let out = "/proc/self/fd/1";
	let pipe = fs::metadata(out)?;
	if env::var_os("JOURNAL_STREAM").is_some()
		|| !fs::read_link(out)?
			.as_os_str()
			.as_encoded_bytes()
			.starts_with(b"pipe:[")
		|| fs::read_link(out)? == fs::read_link("/proc/self/fd/2")?
		|| ![0, uid].contains(&pipe.uid())
		|| pipe.mode() & 0o077 != 0
	{
		return Err("private installer pipe required".into());
	}
	let dir = |p: &Path| -> Result<_> {
		let parent = p.parent().filter(|v| v.is_absolute()).ok_or("absolute path required")?;
		let meta = fs::symlink_metadata(parent)?;
		let mask = if meta.uid() == 0 { 0o007 } else { 0o077 };
		if !meta.is_dir() || ![0, uid].contains(&meta.uid()) || meta.mode() & mask != 0 {
			return Err("protected installation directory required".into());
		}
		Ok(meta)
	};
	dir(path)?;
	let owner = dir(identity)?;
	let root = identity.parent().ok_or("missing credentials directory")?;
	let lock = fs::File::open(root)?;
	lock.try_lock()?;
	if path == identity
		|| owner.uid() != uid
		|| owner.mode() & 0o070 != 0
		|| fs::read_dir(root)?.next().is_some()
		|| !fs::symlink_metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
	{
		return Err("new credentials and absent server settings required".into());
	}
	Ok(lock)
}
