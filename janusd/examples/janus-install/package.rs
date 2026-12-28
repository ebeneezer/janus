// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, VERSION, envelope, platform, target, version};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{fs::File, io::Read, path::Path};
mod download;

/// Pinned DER trust anchor, independent of the package server.
pub(super) fn key() -> Vec<u8> {
	STANDARD
		.decode("MCowBQYDK2VwAyEAJSF/2iv7HuEA4kS0opEezRkVAtmCfZSP/F0jqRb75YM=")
		.expect("release key")
}
pub(super) fn stage(dir: &Path, alpine: bool, local: Option<&str>) -> Result<()> {
	let (abi, prefix) = if alpine {
		("musl", platform::MUSL)
	} else {
		("gnu", platform::GNU)
	};
	let path = dir.join("package");
	if local.is_none() {
		download::fetch(abi, &path)?
	}
	let source = local.map(Path::new).unwrap_or(&path);
	let mut data = Vec::new();
	File::open(source)?
		.take(version::LIMIT as u64 + 1)
		.read_to_end(&mut data)?;
	let n = version::number(VERSION)?;
	if data.len() > version::LIMIT || envelope::verify(key()[12..].try_into()?, prefix, &data) != Some(n) {
		return Err("Invalid signature, release or architecture.".into());
	}
	let file = dir.join("janusd");
	envelope::extract(&data, prefix, &file, version::MAX_BINARY)?;
	tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()?
		.block_on(async {
			if version::build(&file).await? != n || target::identify(&file).await? != prefix {
				return Err("Signed binary does not match the host.".into());
			}
			Ok::<(), Box<dyn std::error::Error + Send + Sync>>(())
		})?;
	println!("Verified Janus {VERSION} ({abi}).");
	Ok(())
}
