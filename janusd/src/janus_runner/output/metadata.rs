// SPDX-License-Identifier: GPL-3.0-or-later
//! Numeric identity and exact signed modification time. Reject sentinel IDs before syscalls.
mod apply;
mod owner;
mod xattrs;
use super::{Result, Warnings};
use rustix::fs::{Gid, Timespec, Timestamps, UTIME_OMIT, Uid};

pub(crate) struct Metadata {
	uid: Uid,
	gid: Gid,
	pub mode: u32,
	times: Timestamps,
	attrs: Vec<(Vec<u8>, Vec<u8>)>,
	omitted: bool,
}
impl Metadata {
	pub fn read(entry: &mut tar::Entry<impl std::io::Read>) -> Result<Self> {
		let h = entry.header();
		let fallback = h.mtime();
		let mut precise = false;
		let uid = u32::try_from(h.uid()?)?;
		let gid = u32::try_from(h.gid()?)?;
		if uid == u32::MAX || gid == u32::MAX {
			return Err("Invalid owner".into());
		}
		let mut meta = Self {
			uid: Uid::from_raw(uid),
			gid: Gid::from_raw(gid),
			mode: h.mode()? & 0o7777,
			times: Timestamps {
				last_access: Timespec {
					tv_sec: 0,
					tv_nsec: UTIME_OMIT,
				},
				last_modification: Timespec { tv_sec: 0, tv_nsec: 0 },
			},
			attrs: Vec::new(),
			omitted: false,
		};
		if let Some(fields) = entry.pax_extensions()? {
			let mut bytes = 0;
			for field in fields {
				let field = field?;
				match field.key_bytes() {
					b"JANUS.mtime_ns" => {
						let ns = field.value()?.parse::<i64>()?;
						precise = true;
						meta.times.last_modification = Timespec {
							tv_sec: ns.div_euclid(1000000000),
							tv_nsec: ns.rem_euclid(1000000000),
						}
					}
					b"JANUS.omitted" => meta.omitted = true,
					key => {
						if let Some(name) = key.strip_prefix(b"JANUS.xattr.") {
							meta.attribute(name, field.value_bytes(), &mut bytes)?;
						}
					}
				}
			}
		}
		if !precise {
			meta.times.last_modification.tv_sec = fallback?.try_into()?;
		}
		Ok(meta)
	}
}
