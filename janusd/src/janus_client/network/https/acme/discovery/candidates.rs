// SPDX-License-Identifier: GPL-3.0-or-later
//! Examine only local Certbot lineages. TLS clients never choose a key path.
use super::*;
#[cfg(test)]
mod tests;

pub(super) fn lineage(live: &Path, host: String) -> Option<Source> {
	let source = |path: PathBuf| Source {
		host: host.clone(),
		fullchain: path.join("fullchain.pem"),
		privkey: path.join("privkey.pem"),
	};
	let exact = live.join(&host);
	if exact.is_dir() {
		return Some(source(exact));
	}
	let (_, parent) = host.split_once('.')?;
	let mut found = None;
	for entry in fs::read_dir(live).ok()? {
		let entry = entry.ok()?;
		let file = entry.file_name();
		let Some(label) = file.to_str() else { continue };
		if !(related(label, &host) || parent.contains('.') && related(label, parent)) {
			continue;
		}
		let candidate = source(entry.path());
		if !covers(&candidate) {
			continue;
		}
		if found.is_some() {
			return None;
		}
		found = Some(candidate);
	}
	found
}

fn related(label: &str, name: &str) -> bool {
	label == name
		|| label
			.strip_prefix(name)
			.and_then(|s| s.strip_prefix('-'))
			.is_some_and(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
}

fn covers(a: &Source) -> bool {
	let Ok(pem) = read(&a.fullchain, false) else {
		return false;
	};
	crate::janus_catalog::tls::decode(pem.as_bytes())
		.is_ok_and(|chain| chain.first().is_some_and(|leaf| subject::matches(leaf, &a.host)))
}
