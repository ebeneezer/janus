// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Hub, Remote, Result, invite::Ticket};
use crate::{
	janus_catalog::tls,
	janus_client::file::{self, Identity},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
static JOIN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
#[cfg_attr(
	any(target_os = "android", target_os = "ios"),
	path = "../../../android/src/identity.rs"
)]
mod identity;
pub(super) async fn enter(h: Hub, key: String) -> Result<()> {
	let _guard = JOIN.try_lock()?;
	let old = file::load()?;
	if !old.servers.is_empty() || !h.names().is_empty() {
		return Err("already joined".into());
	}
	let t = Ticket::parse(&key)?;
	janusd::janus_ident::validate_name(&t.server)?;
	let mut id = Identity::from([("ca.pem".into(), t.ca)]);
	let gate = tls::connect(&id, false)?;
	identity::create(&mut id).await?;
	let tls = tls::connect(&id, true)?;
	let stream = tokio::net::TcpStream::connect(t.addr).await?;
	let mut s = gate.connect(t.addr.ip().into(), stream).await?;
	let body = serde_json::to_vec(&(t.code, &id["cert.pem"]))?;
	s.write_u16(body.len().try_into()?).await?;
	s.write_all(&body).await?;
	if s.read_u8().await? != 1 {
		return Err("join denied".into());
	}
	let peer = Remote { address: t.addr, tls };
	let list = super::directory::fetch(&peer).await?;
	if list.name != t.server {
		return Err("wrong server".into());
	}
	let mut new = old.clone();
	new.identity = id;
	new.servers.insert(t.server.clone(), t.addr);
	file::store(&old, &new)?;
	h.add(t.server, peer);
	Ok(())
}
