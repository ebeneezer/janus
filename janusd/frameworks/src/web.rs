// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Check, Result, Source, Version, registry::get};
use serde_json::Value;
use std::{fs, path::Path};
fn read(path: &Path) -> Result<Value> {
	Ok(serde_json::from_slice(&fs::read(path)?)?)
}
pub(super) fn direct(dir: &Path, installed: bool) -> Result<Vec<Check>> {
	let package = read(&dir.join("package.json"))?;
	let lock = read(&dir.join("package-lock.json"))?;
	let mut jobs = vec![];
	for key in [
		"dependencies",
		"devDependencies",
		"optionalDependencies",
		"peerDependencies",
	] {
		if package.get(key).is_none() {
			continue;
		}
		for (name, declared) in package[key].as_object().ok_or("invalid dependencies")? {
			let path = format!("node_modules/{name}");
			let pin = &lock["packages"][&path]["version"];
			if pin != declared || (installed && read(&dir.join(&path).join("package.json"))?["version"] != *pin) {
				return Err(
					format!("{name}: package, lock and installation must agree. Update pins and run npm ci.").into(),
				);
			}
			let locked = pin.as_str().ok_or("invalid web version")?.parse()?;
			jobs.push(Check {
				source: Source::Npm,
				name: name.clone(),
				locked,
			});
		}
	}
	if jobs.is_empty() {
		return Err("no web dependencies".into());
	}
	Ok(jobs)
}
pub(super) fn latest(name: &str) -> Result<Version> {
	let id = name.replace('/', "%2f");
	let body = get(&format!("https://registry.npmjs.org/{id}/latest"))?;
	let entry: Value = serde_json::from_str(&body)?;
	if entry["name"] != name {
		return Err("wrong package returned".into());
	}
	Ok(entry["version"].as_str().ok_or("missing version")?.parse()?)
}
