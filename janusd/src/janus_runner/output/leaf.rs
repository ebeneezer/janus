// SPDX-License-Identifier: GPL-3.0-or-later
//! Device nodes require an existing nodev mount and local permission to create them.
use super::{Output, Path, Result};
use rustix::{
	fs::{self, FileType, Mode, StatVfsMountFlags},
	io::Errno,
	path::DecInt,
};

pub(crate) enum Leaf {
	File(usize, u64),
	Other(usize, bool),
	Device(usize),
	Skipped,
}
impl Output {
	pub fn device(&mut self, p: &Path, h: &tar::Header, index: usize) -> Result<Leaf> {
		let major = h.device_major()?.ok_or("Missing major")?;
		let minor = h.device_minor()?.ok_or("Missing minor")?;
		let (name, kind) = if h.entry_type().is_block_special() {
			("block", FileType::BlockDevice)
		} else {
			("char", FileType::CharacterDevice)
		};
		let dev = fs::makedev(major, minor);
		if major <= 4095
			&& minor <= 1048575
			&& dev != 0
			&& fs::fstatvfs(&self.stage).is_ok_and(|s| s.f_flag.contains(StatVfsMountFlags::NODEV))
		{
			match fs::mknodat(&self.stage, DecInt::new(index), kind, Mode::empty(), dev) {
				Ok(()) => return Ok(Leaf::Device(index)),
				Err(Errno::PERM | Errno::ACCESS | Errno::OPNOTSUPP | Errno::INVAL | Errno::NOSYS) => (),
				Err(e) => return Err(e.into()),
			}
		}
		self.report.add(p, name, Some((major, minor)));
		Ok(Leaf::Skipped)
	}
}
