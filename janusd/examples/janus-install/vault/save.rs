// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result, Vault, relocate};
use std::{
	fs::{Permissions, symlink_metadata},
	io::ErrorKind::NotFound,
	os::unix::fs::{MetadataExt, PermissionsExt},
};

impl Vault {
	pub(super) fn collect(&mut self, alpine: bool) -> Result<()> {
		if !nix::unistd::Uid::effective().is_root() {
			return Err("Saving an installation requires root.".into());
		}
		self.group("/etc", &["janusd.toml", "janusd.d", "janusd"])?;
		self.group("/var/lib", &["janusd", "janus-update"])?;
		self.group("/opt", &["janusd"])?;
		if alpine {
			self.group("/etc/init.d", &["janusd"])
		} else {
			self.group(
				"/etc/systemd/system",
				&["janusd.service", "janusd-update.service", "janusd-update.timer"],
			)
		}
	}

	fn group(&mut self, parent: &str, names: &[&'static str]) -> Result<()> {
		let mut base = std::path::PathBuf::new();
		for part in Path::new(parent) {
			base.push(part);
			match symlink_metadata(&base) {
				Err(e) if e.kind() == NotFound => return Ok(()),
				Ok(m) if m.is_dir() && m.uid() == 0 && m.mode() & 0o022 == 0 => (),
				_ => return Err(format!("Unsafe parent {}", base.display()).into()),
			}
		}
		let group = self.0.len();
		for &name in names {
			let from = base.join(name);
			if let Err(e) = symlink_metadata(&from) {
				if e.kind() == NotFound {
					continue;
				}
				return Err(e.into());
			}
			if group == self.0.len() {
				let dir = tempfile::Builder::new()
					.prefix(".janus-")
					.permissions(Permissions::from_mode(0o700))
					.tempdir_in(&base)?
					.keep();
				self.0.push((dir, vec![]));
				let meta = symlink_metadata(&self.0[group].0)?;
				if !meta.is_dir() || meta.uid() != 0 || meta.mode() & 0o777 != 0o700 {
					return Err("Unsafe backup directory.".into());
				}
			}
			let (dir, moved) = &mut self.0[group];
			relocate(&from, &dir.join(name))?;
			moved.push(name);
		}
		Ok(())
	}
}
