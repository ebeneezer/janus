// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use tar::{EntryType as T, Header};

#[test]
fn devices_are_reported_and_pipes_can_be_restored_twice() -> Result<()> {
	let dir = tempfile::tempdir()?;
	let path = dir.path();
	let mut a = tar::Builder::new(Vec::new());
	for (name, kind) in [("fifo", T::Fifo), ("block", T::Block), ("char", T::Char)] {
		let mut h = Header::new_gnu();
		h.set_path(name)?;
		h.set_size(0);
		h.set_uid(path.metadata()?.uid().into());
		h.set_gid(path.metadata()?.gid().into());
		h.set_mode(0o600);
		h.set_mtime(1);
		h.set_entry_type(kind);
		h.set_device_major(0)?;
		h.set_device_minor(0)?;
		h.set_cksum();
		a.append(&h, std::io::empty())?;
	}
	let data = a.into_inner()?;
	let m = Meter::default();
	for pass in 1..=2 {
		let mut out = Output::new(path)?;
		for e in tar::Archive::new(data.as_slice()).entries()? {
			super::super::unpack::entry(&mut out, e?, &m)?;
		}
		out.publish(&m)?;
		let warning = out.warnings(0).unwrap();
		assert_eq!(warning["count"], 2);
		assert_eq!(warning["items"][0]["minor"], 0);
		assert!(path.join("fifo").symlink_metadata()?.file_type().is_fifo());
		assert!(!path.join("block").exists() && !path.join("char").exists());
		assert_eq!(m.files.load(std::sync::atomic::Ordering::Relaxed), pass);
	}
	Ok(())
}
