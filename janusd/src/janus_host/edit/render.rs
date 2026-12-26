// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Host, Result, Server};
use crate::janus_host::format;
impl Host {
	pub fn render(&self, raw: &str, old: &Server) -> Result<String> {
		let mut doc = raw
			.parse::<toml_edit::DocumentMut>()
			.map_err(|_| "Invalid server file.")?;
		let encode = |h: &Host| toml_edit::ser::to_document(h).map_err(|_| "Invalid settings.");
		let mut before = encode(&Self::from(old))?;
		let mut after = encode(self)?;
		before.remove("database");
		after.remove("database");
		if let Some(data) = &self.database {
			super::database::apply(&old.database, data, &mut doc)?;
		}
		after.remove("borg_version");
		doc.remove("borg_version");
		for (section, key) in [("backup", "quota_gb"), ("storage", "release_dir")] {
			if let Some(table) = doc.get_mut(section).and_then(toml_edit::Item::as_table_like_mut) {
				table.remove(key);
			}
		}
		if self.backup.is_none() {
			after["backup"] = before["backup"].clone();
		}
		for (k, _) in before.iter() {
			if !after.contains_key(k) {
				doc.remove(k);
			}
		}
		for (key, item) in after.iter() {
			if before.get(key).map(ToString::to_string) != Some(item.to_string()) {
				format::replace(doc.as_table_mut(), key, item);
			}
		}
		crate::janus_host::member::removed(&mut doc, old, &self.clients)
			.map_err(|_| "Check enrolled device certificates.")?;
		Ok(doc.to_string())
	}
}
