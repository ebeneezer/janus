// SPDX-License-Identifier: GPL-3.0-or-later
//! All destinations are exclusive. Roll back only entries created by this invocation.
use super::{BIN, CONFIG, JOB, Result, User};
use std::{
	fs::{self, File},
	io,
	os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt, chown, symlink},
};
const DIR: &str = "/etc/janusd.d";
const DATA: &str = "/etc/janusd.d/janusd.toml";
pub(super) struct Pending(Vec<&'static str>);
impl Pending {
	fn write(&mut self, path: &'static str, mode: u32, mut src: impl io::Read) -> Result<()> {
		let mut f = File::options().write(true).create_new(true).mode(mode).open(path)?;
		self.0.push(path);
		io::copy(&mut src, &mut f)?;
		f.set_permissions(fs::Permissions::from_mode(mode))?;
		f.sync_all()?;
		Ok(())
	}
	pub(super) fn commit(&mut self) {
		self.0.clear()
	}
}
impl Drop for Pending {
	fn drop(&mut self) {
		for p in self.0.iter().rev() {
			let _ = fs::remove_file(p).or_else(|_| fs::remove_dir(p));
		}
	}
}
pub(super) fn stage(user: &User, config: &str, xml: &str) -> Result<Pending> {
	if !std::path::Path::new("/opt").try_exists()? {
		fs::create_dir("/opt")?;
	}
	for path in ["/opt", "/Library/LaunchDaemons", "/private/etc"] {
		let m = fs::symlink_metadata(path)?;
		if !m.is_dir() || m.uid() != 0 || m.mode() & 0o022 != 0 {
			return Err(format!("Unsafe directory: {path}").into());
		}
	}
	let mut pending = Pending(vec![]);
	for (dir, mode) in [("/opt/janusd", 0o755), (DIR, 0o700)] {
		fs::DirBuilder::new().mode(mode).create(dir)?;
		pending.0.push(dir);
		fs::set_permissions(dir, fs::Permissions::from_mode(mode))?;
	}
	pending.write(BIN, 0o755, File::open(std::env::current_exe()?)?)?;
	pending.write(DATA, 0o600, config.as_bytes())?;
	symlink(DATA, CONFIG)?;
	pending.0.push(CONFIG);
	pending.write(JOB, 0o644, xml.as_bytes())?;
	for p in [DATA, DIR] {
		chown(p, Some(user.uid.as_raw()), Some(user.gid.as_raw()))?;
	}
	Ok(pending)
}
