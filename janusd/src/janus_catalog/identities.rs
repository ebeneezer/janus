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
		let id = hex(digest(&SHA256, cert.as_ref()).as_ref());
		if devices.contains_key(name) || devices.values().any(|d| d.id == id) {
			return Err("duplicate device".into());
		}
		let metric = prior
			.and_then(|d| d.values().find(|p| p.id == id))
			.map(|p| p.metric.clone())
			.unwrap_or_default();
		devices.insert(
			name.clone(),
			Device {
				ip,
				cert,
				id,
				replica,
				metric,
			},
		);
	}
	Ok(Arc::new(devices))
}
fn hex(data: &[u8]) -> String {
	use std::fmt::Write;
	let mut s = String::with_capacity(data.len() * 2);
	for b in data {
		write!(s, "{b:02x}").unwrap()
	}
	s
}
