// SPDX-License-Identifier: GPL-3.0-or-later
//! Apply directory attributes after children and only to the directories created by this run.
use super::{Metadata, Meter, Output, PathBuf, Result, target};
use rustix::fs::fstat;

pub(super) struct Folder {
	meta: Metadata,
	identity: Option<(u64, u64)>,
}
impl Output {
	pub fn folder(&mut self, p: PathBuf, mut meta: Metadata) -> Result<()> {
		meta.defer(&mut self.deferred);
		if self.folders.insert(p, Folder { meta, identity: None }).is_some() {
			return Err("Duplicate folder".into());
		}
		Ok(())
	}
	pub(super) fn prepare(&mut self, m: &Meter) -> Result<()> {
		for (p, folder) in &mut self.folders {
			m.check()?;
			let (fd, created) = target::directory(&self.root, p, true)?;
			if created {
				let st = fstat(&fd)?;
				folder.identity = Some((st.st_dev, st.st_ino));
			} else {
				self.report.record(p, "existing");
			}
		}
		Ok(())
	}
	pub(super) fn finish(&mut self) -> Result<()> {
		for (p, folder) in self.folders.iter().rev() {
			let Some(identity) = folder.identity else { continue };
			let (fd, _) = target::directory(&self.root, p, false)?;
			let st = fstat(&fd)?;
			if identity != (st.st_dev, st.st_ino) {
				return Err("Restore directory changed".into());
			}
			folder
				.meta
				.apply(&fd, p, &mut self.report, Metadata::inherited(&fd, false))?;
		}
		Ok(())
	}
}
