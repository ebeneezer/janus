// SPDX-License-Identifier: GPL-3.0-or-later
//! Consume existing ACME output. Never read an ACME account key or DNS credentials.
use super::*;
use serde::{Deserialize, Serialize};
use std::{
	fs,
	io::Read,
	os::unix::fs::MetadataExt,
	path::{Path, PathBuf},
};
mod discovery;
pub(super) use discovery::detect;
#[derive(Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
	pub host: String,
	pub fullchain: PathBuf,
	pub privkey: PathBuf,
}
impl Source {
	pub(super) fn read(&self) -> Result<Certificate> {
		if !crate::janus_catalog::transport::contact::valid(&self.host) {
			return Err("invalid HTTPS name".into());
		}
		let name = self.host.to_ascii_lowercase();
		let chain = read(&self.fullchain, false)?;
		let key = read(&self.privkey, true)?;
		Ok(Certificate {
			name,
			chain,
			key,
			local: false,
		})
	}
}
fn read(path: &Path, secret: bool) -> Result<String> {
	if !path.is_absolute() {
		return Err("absolute certificate paths required".into());
	}
	use std::os::unix::fs::OpenOptionsExt;
	let file = fs::File::options()
		.read(true)
		.custom_flags(rustix::fs::OFlags::NONBLOCK.bits() as i32)
		.open(path)?;
	let info = file.metadata()?;
	let uid = fs::metadata("/proc/self")?.uid();
	if !info.is_file() || ![0, uid].contains(&info.uid()) || info.mode() & if secret { 0o037 } else { 0o022 } != 0 {
		return Err("insecure HTTPS file permissions".into());
	}
	let mut data = String::new();
	file.take(65537).read_to_string(&mut data)?;
	if data.len() > 65536 {
		return Err("oversized certificate or key".into());
	}
	Ok(data)
}
