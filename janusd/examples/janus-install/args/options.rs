// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::collections::BTreeMap;
pub(super) fn parse(mut args: impl Iterator<Item = String>) -> Result<BTreeMap<String, String>> {
	let mut values = BTreeMap::new();
	while let Some(k) = args.next() {
		let v = match k.as_str() {
			"--client" | "--server" | "--yes" | "--check" => String::new(),
			"--interfaces" | "--backup-roots" | "--restore-roots" | "--name" | "--address" | "--database"
			| "--package" => args
				.next()
				.filter(|v| !v.starts_with("--") && !v.trim().is_empty())
				.ok_or("Missing option value.")?,
			_ => return Err("Unknown option. See --help.".into()),
		};
		if values.insert(k, v).is_some() {
			return Err("Duplicate option.".into());
		}
	}
	Ok(values)
}
