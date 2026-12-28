// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{collections::BTreeSet, path::Path};
use toml_edit::{Array, DocumentMut, value};
pub(super) fn settings(addrs: &[(String, IpAddr)], v: &mut Values, auto: bool) -> Result<String> {
	let mut doc = DocumentMut::new();
	let names: BTreeSet<_> = addrs.iter().map(|(n, _)| n.as_str()).collect();
	doc["web_interfaces"] = value(names.into_iter().collect::<Array>());
	for (key, option) in [("backup_roots", "--backup-roots"), ("restore_roots", "--restore-roots")] {
		let roots = match v.remove(option) {
			Some(s) => s,
			None if auto => String::new(),
			None => ask(&format!("{key} (absolute directories separated by ':') [none]"))?,
		};
		if roots.is_empty() {
			continue;
		}
		for item in roots.split(':') {
			let path = Path::new(item);
			if !path.is_absolute() || !path.is_dir() || path.canonicalize()? != path || item.chars().any(char::is_control)
			{
				return Err("Select existing absolute directories without symlinks.".into());
			}
		}
		doc[key] = value(roots);
	}
	Ok(doc.to_string())
}
