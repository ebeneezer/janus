// SPDX-License-Identifier: GPL-3.0-or-later
//! A directory's timestamps also change when its children change.
use std::{
	fs::Metadata,
	hash::{DefaultHasher, Hash, Hasher},
	os::unix::fs::MetadataExt,
};

#[derive(Clone, Copy, PartialEq)]
pub(in crate::janus_runner::backup) struct Stamp {
	pub bytes: u64,
	pub(super) fingerprint: u64,
}

impl Stamp {
	/// Compare identity and relevant metadata even when byte totals agree.
	pub fn new(s: &Metadata, bytes: u64) -> Self {
		let mut h = DefaultHasher::new();
		(s.dev(), s.ino(), s.mode(), s.uid(), s.gid(), s.rdev()).hash(&mut h);
		if !s.is_dir() {
			(s.mtime(), s.mtime_nsec(), s.ctime(), s.ctime_nsec()).hash(&mut h);
		}
		Self {
			bytes,
			fingerprint: h.finish(),
		}
	}
}
