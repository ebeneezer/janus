// SPDX-License-Identifier: GPL-3.0-or-later
//! The browser cannot change which destinations receive a server credential.
use super::Result;
use crate::{configuration::Database, janus_host::format};
use toml_edit::{DocumentMut, Item, Table};
#[cfg(test)]
mod tests;

pub(super) fn apply(old: &Database, new: &Database, doc: &mut DocumentMut) -> Result<()> {
	if !new.trusted_endpoints.is_empty() || !old.accepts(new) {
		return Err("Approve this endpoint or SQLite path in [database] trusted_endpoints on the server first.");
	}
	new.validate().map_err(|_| "Check database parameters.")?;
	let encode = |d: &Database| toml_edit::ser::to_document(d).map_err(|_| "Invalid database fields.");
	let before = encode(old)?;
	let after = encode(new)?;
	if before.to_string() == after.to_string() {
		return Ok(());
	}
	if new.backend.is_none() {
		return Err("Select a database backend.");
	}
	let entry = doc.entry("database").or_insert(Item::Table(Table::new()));
	let table = entry.as_table_mut().ok_or("Use a [database] section on the server.")?;
	for (key, value) in after.iter() {
		if before.get(key).map(ToString::to_string) != Some(value.to_string()) {
			format::replace(table, key, value);
		}
	}
	Ok(())
}
