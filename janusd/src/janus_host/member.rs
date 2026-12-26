// SPDX-License-Identifier: GPL-3.0-or-later
//! One settings writer for admission and replication.
use super::{Server, disk::File, save};
use crate::{
	BoxError,
	janus_catalog::{devices, tls},
};
use std::{collections::BTreeSet, net::IpAddr};
use toml_edit::{DocumentMut, value};
mod revoke;
pub(crate) use revoke::reconcile;
type Result<T> = std::result::Result<T, BoxError>;

mod identity;
use identity::identity;

/// Never let admission override an earlier revocation.
pub(crate) async fn register(ip: IpAddr, pem: String, code: &str) -> Result<()> {
	let id = identity(&pem)?;
	let guard = save::WRITER.lock().await;
	let file = File::load()?;
	let initial = crate::janus_hive::invite::consume(code)?;
	if let Some(raw) = &initial
		&& (file.raw != *raw || file.cfg.hive_founded != Some(false))
	{
		return Err("initial settings changed".into());
	}
	if file.cfg.revoked.contains(&id) {
		return Err("revoked device".into());
	}
	let name = format!("device-{}", &id[..24]);
	if file.cfg.clients.contains_key(&name) && file.cfg.members.get(&name) == Some(&pem) {
		return Ok(());
	}
	let mut doc: DocumentMut = file.raw.parse()?;
	if initial.is_some() {
		doc["hive_founded"] = value(true);
	}
	add(&mut doc, &file.cfg, &id, ip, pem)?;
	store(&file, doc).await?;
	drop(guard);
	Ok(())
}
fn add(doc: &mut DocumentMut, c: &Server, id: &str, ip: IpAddr, pem: String) -> Result<()> {
	let name = format!("device-{}", &id[..24]);
	if c.clients.contains_key(&name) || c.replicas.contains_key(&name) || c.members.contains_key(&name) {
		return Err("duplicate identity".into());
	}
	doc["clients"][&name] = value(ip.to_string());
	doc["members"][&name] = value(pem);
	Ok(())
}
mod sync;
pub(crate) use sync::{merge, removed};
async fn store(file: &File, doc: DocumentMut) -> Result<()> {
	let raw = doc.to_string();
	let next = Server::parse(&raw)?;
	devices::load(&next, None)?;
	save::install(file, &raw, next).await?;
	Ok(())
}
