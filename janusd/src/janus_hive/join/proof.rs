// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Identity, Remote, Result, Ticket, file, identity};
use aws_lc_rs::digest::{SHA256, digest};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsConnector;

// Persist a pending key, never the invitation. No contact becomes active before verification.
pub(super) async fn prepare(old: &mut file::Client, id: &mut Identity, key: &str) -> Result<bool> {
	let marker = B64.encode(digest(&SHA256, key.trim().as_bytes()));
	if old.identity.get("pending") == Some(&marker) {
		for k in ["key.pem", "cert.pem"] {
			id.insert(k.into(), old.identity.get(k).ok_or("missing pending identity")?.clone());
		}
		return Ok(true);
	}
	identity::create(id).await?;
	let mut next = old.clone();
	next.identity = id.clone();
	next.identity.insert("pending".into(), marker);
	file::store(old, &next)?;
	*old = next;
	Ok(false)
}

pub(super) async fn register(p: &Remote, gate: &TlsConnector, t: &Ticket, cert: &str) -> Result<()> {
	let (mut s, _) = p.open(gate).await?;
	let body = serde_json::to_vec(&(&t.code, cert))?;
	s.write_u16(body.len().try_into()?).await?;
	s.write_all(&body).await?;
	s.flush().await?;
	let mut proof = p.tls.connect(t.addr.ip().into(), s).await?;
	if proof.read_u8().await? != 1 {
		return Err("join denied".into());
	}
	Ok(())
}
