// SPDX-License-Identifier: GPL-3.0-or-later
//! System credentials on the server. Locally generated device identity on the client.
use super::{Result, tls::credential};
use crate::janus_client::file::Identity;
use std::fs;
pub(super) fn bundle() -> Result<Identity> {
	let path = credential("identity")?;
	if path.try_exists()? {
		return Ok(serde_json::from_slice(&fs::read(path)?)?);
	}
	Ok(Identity::new())
}
pub(crate) fn get(name: &str) -> Result<Option<Vec<u8>>> {
	if let Some(value) = bundle()?.remove(name) {
		return Ok(Some(value.into_bytes()));
	}
	let p = credential(name)?;
	if !p.try_exists()? {
		return Ok(None);
	}
	Ok(Some(fs::read(p)?))
}
pub(crate) fn read(name: &str) -> Result<Vec<u8>> {
	get(name)?.ok_or_else(|| "missing device credential".into())
}

/// A credentialled loopback server must retain TLS after its final peer leaves.
pub(crate) fn provisioned() -> bool {
	["identity", "cert.pem"]
		.iter()
		.any(|name| super::tls::credential(name).is_ok_and(|p| p.exists()))
}
