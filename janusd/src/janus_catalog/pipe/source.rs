// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, archive};
use std::{
	ffi::OsString,
	os::unix::ffi::OsStringExt,
	path::Path,
	process::{Command, Stdio},
};

pub(super) struct Source<'a> {
	pub path: &'a Path,
	pub id: &'a str,
	pub v2: bool,
	pub cache: &'a Path,
}
impl Source<'_> {
	pub fn target(&self) -> Result<OsString> {
		if self.v2 {
			return Ok(format!("aid:{}", self.id).into());
		}
		if self.path.join("lock.exclusive").try_exists()? {
			return Err("repository busy".into());
		}
		let out = archive::command(Some(self.cache))?
			.args(["list", "--bypass-lock", "--format", "{id}{NUL}{barchive}{NUL}"])
			.arg(self.path)
			.output()?;
		if !out.status.success() {
			return Err("archive lookup failed".into());
		}
		let mut values = out.stdout.split(|v| *v == 0);
		while let (Some(id), Some(name)) = (values.next(), values.next()) {
			if id == self.id.as_bytes() {
				let mut target = self.path.as_os_str().to_owned();
				target.push("::");
				target.push(OsString::from_vec(name.to_vec()));
				return Ok(target);
			}
		}
		Err("unknown archive ID".into())
	}
	pub fn cmd(&self, op: &str) -> Result<Command> {
		let mut cmd = archive::command(Some(self.cache))?;
		cmd.arg(op).stdout(Stdio::piped());
		if self.v2 {
			cmd.arg("-r").arg(self.path);
			if op == "export-tar" {
				cmd.args(["--tar-format", "GNU"]);
			}
		} else {
			cmd.args(["--bypass-lock", "--consider-part-files"]);
		}
		Ok(cmd)
	}
}
