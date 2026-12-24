// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, TlsConnector, connect, secret};
use crate::{configuration::Server, janus_client::file::Identity};
pub(crate) fn outbound(c: &Server, name: &str) -> Result<TlsConnector> {
	let Some(ca) = c.replica_ca.get(name) else {
		return super::client();
	};
	let cert = c.outbound_cert.clone().ok_or("no replica identity")?;
	let key = String::from_utf8(secret::read("key.pem")?)?;
	connect(
		&Identity::from([
			("ca.pem".into(), ca.clone()),
			("cert.pem".into(), cert),
			("key.pem".into(), key),
		]),
		true,
	)
}
pub(crate) fn for_host(identity: &Identity, name: &str, default: &TlsConnector) -> Result<TlsConnector> {
	let Some(root) = identity.get(&format!("ca:{name}")) else {
		return Ok(default.clone());
	};
	let mut id = identity.clone();
	if !id.contains_key("cert.pem") {
		for item in ["cert.pem", "key.pem"] {
			id.insert(item.into(), String::from_utf8(secret::read(item)?)?);
		}
	}
	id.insert("ca.pem".into(), root.clone());
	connect(&id, true)
}
