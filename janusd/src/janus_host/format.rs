// SPDX-License-Identifier: GPL-3.0-or-later
use toml_edit::{Item, Table};

/// Preserve comments on existing settings and keep sections as TOML tables.
pub(super) fn replace(doc: &mut Table, key: &str, item: &Item) {
	let mut next = item.clone();
	if next.is_inline_table() || next.is_table() {
		let Ok(table) = next.into_table() else { return };
		if let Some(t) = doc.get_mut(key).and_then(Item::as_table_mut) {
			t.retain(|k, _| table.contains_key(k));
			for (k, value) in table.iter() {
				replace(t, k, value);
			}
			return;
		}
		next = Item::Table(table);
	} else if let Some(v) = next.as_value_mut()
		&& let Some(old) = doc.get(key).and_then(Item::as_value)
	{
		*v.decor_mut() = old.decor().clone();
	}
	doc.insert(key, next);
}
