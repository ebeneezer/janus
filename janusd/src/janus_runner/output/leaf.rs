// SPDX-License-Identifier: GPL-3.0-or-later
//! Device numbers describe the source machine. Never instantiate them on a restore host.
use super::{Output, PathBuf, Result};
use serde_json::{Value, json};
use std::os::unix::ffi::OsStrExt;

pub(crate) enum Leaf {
	Staged(PathBuf, bool),
	Device(&'static str, u32, u32),
}
impl Leaf {
	pub fn device(h: &tar::Header) -> Result<Self> {
		let major = h.device_major()?.ok_or("Missing major")?;
		let minor = h.device_minor()?.ok_or("Missing minor")?;
		Ok(Self::Device(
			if h.entry_type().is_block_special() {
				"block"
			} else {
				"char"
			},
			major,
			minor,
		))
	}
}
impl Output {
	pub fn warnings(&self, bytes: u64) -> Option<Value> {
		let mut used = 0;
		let mut count = 0;
		let mut items = Vec::new();
		for (p, leaf) in &self.files {
			let Leaf::Device(kind, major, minor) = leaf else {
				continue;
			};
			count += 1;
			if used >= crate::janus_hive::CHANGE_BYTES {
				continue;
			}
			let path = p
				.to_str()
				.map(str::to_owned)
				.unwrap_or_else(|| p.as_os_str().as_bytes().escape_ascii().to_string());
			let row = json!({"kind":kind,"major":major,"minor":minor,"path":format!("/{path}")});
			used += row.to_string().len() + 1;
			if used <= crate::janus_hive::CHANGE_BYTES {
				items.push(row);
			}
		}
		(count != 0).then(|| json!({"devices":true,"count":count,"planned":bytes,"items":items}))
	}
}
