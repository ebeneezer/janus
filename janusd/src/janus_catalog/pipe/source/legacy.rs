// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Group, Path, Result, Stdio, archive,
	revision::{Revision, revision},
};
use std::{
	collections::HashMap,
	ffi::OsString,
	io::{BufRead, BufReader, Read},
	os::unix::ffi::{OsStrExt, OsStringExt},
};
pub(super) struct Manifest {
	pub before: Revision,
	names: HashMap<Vec<u8>, Vec<u8>>,
}
impl Manifest {
	pub fn load(path: &Path, cache: &Path, groups: &[Group]) -> Result<Self> {
		let before = revision(path)?;
		let mut names: HashMap<_, _> = groups.iter().map(|g| (g.1.as_bytes().to_vec(), Vec::new())).collect();
		let mut child = archive::command(Some(cache))?
			.args(["list", "--lock-wait=30", "--format", "{id}{NUL}{barchive}{NUL}"])
			.arg(literal(path.as_os_str().as_bytes()))
			.stdout(Stdio::piped())
			.stderr(Stdio::null())
			.spawn()?;
		let read = (|| -> Result<()> {
			let mut input = BufReader::new(child.stdout.take().ok_or("missing inventory")?);
			let mut id = [0u8; 65];
			let mut name = Vec::new();
			while !input.fill_buf()?.is_empty() {
				input.read_exact(&mut id)?;
				name.clear();
				(&mut input).take(1 << 20).read_until(0, &mut name)?;
				if id[64] != 0 || name.pop() != Some(0) {
					return Err("bad inventory".into());
				}
				if let Some(slot) = names.get_mut(&id[..64]) {
					slot.clone_from(&name);
				}
			}
			Ok(())
		})();
		let ok = child.wait()?.success();
		read?;
		if !ok || names.values().any(Vec::is_empty) {
			return Err("unknown archive ID".into());
		}
		Ok(Self { before, names })
	}
	pub fn target(&self, path: &Path, id: &str) -> Result<OsString> {
		let mut target = literal(path.as_os_str().as_bytes());
		target.push("::");
		target.push(literal(self.names.get(id.as_bytes()).ok_or("unknown archive ID")?));
		Ok(target)
	}
}
fn literal(b: &[u8]) -> OsString {
	let mut data = Vec::new();
	for &c in b {
		data.push(c);
		if matches!(c, b'{' | b'}') {
			data.push(c);
		}
	}
	OsString::from_vec(data)
}
