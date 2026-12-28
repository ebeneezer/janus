// SPDX-License-Identifier: GPL-3.0-or-later
//! Skip unchanged timer ticks. Manual synchronization and writes bypass this hint.
use super::{Path, Result, Revision, view};
use std::{
	collections::HashMap,
	fs,
	os::unix::fs::MetadataExt,
	time::{Duration, Instant},
};

type Stamp = (u64, u64, i64, i64);
#[derive(PartialEq)]
pub(in crate::janus_index) enum Mark {
	Legacy(u64, [Stamp; 2]),
	Modern(Revision),
}
impl Mark {
	pub(in crate::janus_index) fn read(path: &Path, two: bool) -> Result<Self> {
		if two {
			return Ok(Self::Modern(Revision::modern(path)?));
		}
		let tx = view::revision(path)?;
		let stamp = |name: &str| -> Result<Stamp> {
			let m = fs::symlink_metadata(path.join(name))?;
			if !m.is_file() {
				return Err("repository identity changed".into());
			}
			Ok((m.dev(), m.ino(), m.ctime(), m.ctime_nsec()))
		};
		Ok(Self::Legacy(tx, [stamp("config")?, stamp(&format!("index.{tx}"))?]))
	}
}
#[derive(Default)]
pub(in crate::janus_index) struct Cache(HashMap<String, (Mark, Instant)>);
impl Cache {
	pub(in crate::janus_index) fn fresh(&self, name: &str, m: &Mark) -> bool {
		self
			.0
			.get(name)
			.is_some_and(|(old, t)| old == m && t.elapsed() < Duration::from_secs(3600))
	}
	pub(in crate::janus_index) fn expire(&mut self, name: &str) {
		self.0.remove(name);
	}
	pub(in crate::janus_index) fn remember(&mut self, name: &str, m: Mark) {
		self.0.insert(name.into(), (m, Instant::now()));
	}
}
