// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Server, disk::File, save};
use crate::{BoxError, janus_catalog::tls};
use aws_lc_rs::digest::{SHA256, digest};
use std::net::IpAddr;

pub(crate) async fn register(ip: IpAddr, pem: String) -> Result<(), BoxError> {
	if pem.len() > 4096
		|| !pem.starts_with("-----BEGIN CERTIFICATE-----")
		|| !pem.trim().ends_with("-----END CERTIFICATE-----")
		|| pem.matches("-----BEGIN").count() != 1
	{
		return Err("invalid identity".into());
	}
	let certs = tls::decode(pem.as_bytes())?;
	let cert = certs.first().ok_or("missing certificate")?;
	let hash = digest(&SHA256, cert.as_ref());
	let name = format!(
		"device-{}",
		hash.as_ref()[..12]
			.iter()
			.map(|b| format!("{b:02x}"))
			.collect::<String>()
	);
	let _guard = save::WRITER.lock().await;
	let file = File::load()?;
	if file.cfg.members.get(&name) == Some(&pem) {
		return Ok(());
	}
	if file.cfg.clients.contains_key(&name) || file.cfg.replicas.contains_key(&name) {
		return Err("duplicate identity".into());
	}
	let mut doc = file.raw.parse::<toml_edit::DocumentMut>()?;
	doc["clients"][&name] = toml_edit::value(ip.to_string());
	doc["members"][&name] = toml_edit::value(pem);
	let raw = doc.to_string();
	let next = Server::parse(&raw)?;
	save::install(&file, &raw, next).await?;
	tracing::info!(%name,"device admitted");
	Ok(())
}
