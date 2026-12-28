// SPDX-License-Identifier: GPL-3.0-or-later
//! Preserve user attributes supported by Borg's PAX reader. Report omissions.
use super::{Changes, Path};
use crate::janus_catalog::backup::wire::options::{LIMIT, MAX_VALUE, allowed};
use rustix::fs::{fgetxattr, flistxattr};
use std::fs::File;
pub(super) struct Attrs {
	names: Vec<u8>,
	value: Vec<u8>,
	pub data: Vec<u8>,
}
impl Default for Attrs {
	fn default() -> Self {
		Self {
			names: vec![0; 65536],
			value: vec![0; MAX_VALUE],
			data: Vec::new(),
		}
	}
}
impl Attrs {
	pub fn read(&mut self, f: &File, path: &Path, modern: bool, report: &mut Changes) {
		self.data.clear();
		let n = match flistxattr(f, &mut self.names[..]) {
			Ok(0) | Err(rustix::io::Errno::NOTSUP) => return,
			Ok(n) => n,
			Err(_) => return report.omitted(path, "attributes"),
		};
		let mut skipped = false;
		for k in self.names[..n].split(|b| *b == 0).filter(|k| !k.is_empty()) {
			if !modern || !allowed(k) {
				skipped = true;
				continue;
			}
			let Ok(size) = fgetxattr(f, k, &mut self.value[..]) else {
				skipped = true;
				continue;
			};
			if self.data.len() + size + k.len() + 5 > LIMIT {
				skipped = true;
				continue;
			}
			self.data.push(k.len() as u8);
			self.data.extend_from_slice(&(size as u32).to_be_bytes());
			self.data.extend_from_slice(k);
			self.data.extend_from_slice(&self.value[..size]);
		}
		if skipped {
			report.omitted(path, "attributes")
		}
	}
}
