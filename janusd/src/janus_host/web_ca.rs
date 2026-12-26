// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Server, disk::File, save};
use crate::{BoxError, configuration::WebCa};
use toml_edit::{DocumentMut, Item};

/// Read only the active configuration, including completed revocations.
pub(crate) fn current() -> Result<Server, BoxError> {
	Ok(File::load()?.cfg)
}

/// Persist against the exact membership snapshot used during the issuer vote.
pub(crate) async fn store(c: &Server, ca: WebCa) -> Result<(), BoxError> {
	let guard = save::WRITER.lock().await;
	let file = File::load()?;
	if &file.cfg != c {
		return Err("Hive configuration changed".into());
	}
	let mut doc = file.raw.parse::<DocumentMut>().map_err(|_| "invalid server file")?;
	doc["web_ca"] = Item::Table(toml_edit::ser::to_document(&ca)?.into_table());
	let raw = doc.to_string();
	let next = Server::parse(&raw)?;
	if next.web_ca.as_ref() != Some(&ca) {
		return Err("web authority persistence failed".into());
	}
	save::install(&file, &raw, next).await?;
	drop(guard);
	Ok(())
}
