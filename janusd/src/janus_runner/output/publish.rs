// SPDX-License-Identifier: GPL-3.0-or-later
//! Check every collision before committing. Retain only the current parent descriptor.
use super::{Leaf, Meter, Output, Path, Result, target};
mod collision;

impl Output {
	pub fn publish(&mut self, m: &Meter) -> Result<()> {
		let private = self.dir.path().file_name().ok_or("Missing staging directory")?;
		for p in self.files.keys().chain(self.folders.keys()) {
			if p.starts_with(private)
				|| p.ancestors().skip(1).any(|a| self.files.contains_key(a))
				|| self.folders.contains_key(p) && self.files.contains_key(p)
			{
				return Err("Conflicting archive paths".into());
			}
		}
		self.prepare(m)?;
		self.pass(false, m)?;
		m.check()?;
		self
			.pass(true, m)
			.and_then(|()| self.finish())
			.map_err(|_| "Publication stopped. Some files may have been replaced.".into())
	}

	fn pass(&self, commit: bool, m: &Meter) -> Result<()> {
		let mut cached = None;
		for (p, leaf) in &self.files {
			if matches!(leaf, Leaf::Skipped) {
				continue;
			}
			if !commit {
				m.check()?
			}
			let parent = p.parent().ok_or("Invalid path")?;
			if !matches!(&cached,Some((last,_)) if *last==parent) {
				cached = Some((parent, target::directory(&self.root, parent, !commit)?.0));
			}
			let (_, dir) = cached.as_ref().ok_or("No parent")?;
			let name = Path::new(p.file_name().ok_or("Invalid name")?);
			leaf.publish(&self.stage, dir, name, commit)?;
		}
		Ok(())
	}
}
