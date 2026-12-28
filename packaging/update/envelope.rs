// SPDX-License-Identifier: GPL-3.0-or-later
//! Common signature and binary checks for first installation and updates.
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use std::{
	fs::{File, Permissions},
	io::{self, Cursor, Read},
	os::unix::fs::PermissionsExt,
	path::Path,
};

/// Authenticate the target and version before parsing any archive content.
pub fn verify(key: &[u8; 32], target: &[u8], data: &[u8]) -> Option<u64> {
	let (sig, message) = data.split_at_checked(64)?;
	let encoded = message.strip_prefix(target)?.get(..8)?;
	UnparsedPublicKey::new(&ED25519, key).verify(message, sig).ok()?;
	Some(u64::from_be_bytes(encoded.try_into().ok()?))
}
/// Write only the signed daemon. No ZIP paths are resolved on the host.
pub fn extract(
	data: &[u8],
	target: &[u8],
	path: &Path,
	limit: u64,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
	let bytes = data.get(64 + target.len() + 8..).ok_or("short package")?;
	let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
	zip.validate_header_consistency()?;
	let file = zip.by_name("janusd")?;
	let size = file.size();
	if size > limit || !file.is_file() {
		return Err("invalid binary".into());
	}
	let mut out = File::create_new(path)?;
	if io::copy(&mut file.take(size + 1), &mut out)? != size {
		return Err("incorrect binary size".into());
	}
	out.set_permissions(Permissions::from_mode(0o755))?;
	out.sync_all()?;
	Ok(())
}
