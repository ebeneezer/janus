// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Result,
	devices::{Device, Devices},
	tls,
};
use crate::configuration::Server;
use aws_lc_rs::digest::{SHA256, digest};
use std::sync::Arc;

pub(crate) fn load(cfg: &Server, prior: Option<&Devices>) -> Result<Arc<Devices>> {
	let mut devices = Devices::new();
	let clients = cfg.clients.iter().map(|(k, v)| (k, *v, false));
	let replicas = cfg.replicas.iter().map(|(k, v)| (k, v.ip(), true));
	for (name, ip, replica) in clients.chain(replicas) {
		janusd::janus_ident::validate_name(name)?;
		let cert = if let Some(pem) = cfg.members.get(name) {
			tls::decode(pem.as_bytes())?
		} else {
			tls::certs(&format!("{name}.pem"))?
		}
		.into_iter()
		.next()
		.ok_or("empty certificate")?;
		let id = fingerprint(cert.as_ref());
		if cfg.revoked.contains(&id) || devices.contains_key(name) || devices.values().any(|d| d.id == id) {
			return Err("duplicate or revoked device".into());
		}
		let old = prior.and_then(|d| d.values().find(|p| p.id == id));
		let mut next = Device {
			ip,
			cert,
			id,
			replica,
			metric: old.map(|p| p.metric.clone()).unwrap_or_default(),
			revoked: Default::default(),
		};
		if let Some(p) = old.filter(|p| p.matches(&next)) {
			next.revoked = p.revoked.clone();
		}
		devices.insert(name.clone(), next);
	}
	Ok(Arc::new(devices))
}
/// Stable certificate identity, independent of PEM formatting or transport address.
pub(crate) fn fingerprint(data: &[u8]) -> String {
	use std::fmt::Write;
	let mut s = String::with_capacity(64);
	for b in digest(&SHA256, data).as_ref() {
		write!(s, "{b:02x}").expect("writing to String");
	}
	s
}
