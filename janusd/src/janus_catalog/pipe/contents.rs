// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Group, Result, select, source::Source};
use std::{
	io::{self, Write},
	process::Stdio,
};
mod entries;
pub(super) fn export(groups: Vec<Group>, v2: bool, out: impl Write) -> Result<()> {
	let cache = tempfile::tempdir()?;
	let mut tar = tar::Builder::new(io::BufWriter::with_capacity(131072, out));
	for (path, id, rows) in groups {
		let s = Source {
			path: &path,
			id: &id,
			v2,
			cache: cache.path(),
		};
		let target = s.target()?;
		let mut files = select::verify(&s, &target, rows)?;
		let filter = files
			.keys()
			.all(|p| std::str::from_utf8(p).is_ok_and(|n| !n.contains(['\n', '\r']) && n.trim() == n));
		let mut cmd = s.cmd("export-tar")?;
		if filter {
			cmd.args(["--patterns-from", "/dev/stdin"]).stdin(Stdio::piped());
		}
		let mut proc = cmd.arg(&target).arg("-").spawn()?;
		let result = (|| -> Result<()> {
			if let Some(mut stdin) = proc.stdin.take() {
				for p in files.keys() {
					stdin.write_all(b"+ pf:")?;
					stdin.write_all(p)?;
					stdin.write_all(b"\n")?;
				}
				stdin.write_all(b"- re:.*\n")?;
			}
			let stream = proc.stdout.take().unwrap();
			entries::copy(&mut files, &mut tar, stream)
		})();
		if result.is_err() {
			let _ = proc.kill();
		}
		let status = proc.wait()?;
		result?;
		if !status.success() || !files.is_empty() || (!v2 && s.target()? != target) {
			return Err("archive changed or export incomplete".into());
		}
	}
	tar.into_inner()?.flush()?;
	Ok(())
}

#[cfg(test)]
mod tests;
