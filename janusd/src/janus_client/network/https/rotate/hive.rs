// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::janus_hive::Hub;
use rcgen::{CertificateParams, KeyPair};
mod addresses;
mod request;
pub(super) use request::WAIT;
const LABEL: &str = "Janus Hive";

pub(super) async fn select(addr: SocketAddr, old: &file::Client, r: &mut Running) -> Check<()> {
	let names = addresses::list(addr);
	let name = names.first().ok_or(INVALID)?;
	let mut state = old.tls_state.clone();
	let meta = state.get_or_insert_default();
	if meta.provider == LABEL
		&& meta.renew > now()
		&& meta.names == names
		&& let Some(c) = &old.https
		&& c.pinned(&meta.root)
		&& c.load().is_ok()
	{
		return r.activate(c.clone(), LABEL, meta.renew);
	}
	let key = KeyPair::generate().map_err(|_| INVALID)?;
	let csr = CertificateParams::new(names.clone())
		.and_then(|p| p.serialize_request(&key))
		.and_then(|p| p.pem())
		.map_err(|_| INVALID)?;
	let c = request::obtain(&r.hub, &meta.root, name, key.serialize_pem(), csr).await?;
	let live = c.load().map_err(|_| INVALID)?;
	let chain = crate::janus_catalog::tls::decode(c.chain.as_bytes()).map_err(|_| INVALID)?;
	for n in &names {
		let host = ServerName::try_from(n.as_str()).map_err(|_| INVALID)?;
		webpki::EndEntityCert::try_from(&chain[0])
			.and_then(|v| v.verify_is_valid_for_subject_name(&host))
			.map_err(|_| INVALID)?;
	}
	meta.names = names;
	meta.root = live.root.as_deref().ok_or(INVALID)?.to_string();
	meta.renew = now() + (live.until - now()) * 2 / 3;
	meta.provider = LABEL.into();
	meta.issuer.clear();
	let latest = file::load().map_err(|_| SAVE)?;
	if latest.https != old.https
		|| latest.web_tls != old.web_tls
		|| latest.acme != old.acme
		|| latest.tls_state != old.tls_state
		|| !old.servers.iter().all(|(k, v)| latest.servers.get(k) == Some(v))
	{
		return Err(SAVE);
	}
	let next = file::Client {
		tls_state: state,
		..latest.clone()
	};
	r.store(&latest, next, c)
}
