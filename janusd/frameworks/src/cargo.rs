// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Check, Result, Source, Version, registry::get};
use std::{fs, path::Path};
pub(super) fn direct(path: &Path) -> Result<Vec<Check>> {
	let lock: toml::Table = toml::from_str(&fs::read_to_string(path)?)?;
	let packages = lock["package"].as_array().ok_or("missing lock entries")?;
	let mut jobs = vec![];
	for root in ["janusd", "janus-frameworks"] {
		let node = packages
			.iter()
			.find(|p| p["name"].as_str() == Some(root))
			.ok_or("missing root package")?;
		let deps = node["dependencies"].as_array().ok_or("missing direct dependencies")?;
		for dep in deps {
			let mut words = dep.as_str().ok_or("invalid dependency")?.split_whitespace();
			let name = words.next().ok_or("missing dependency")?;
			if name == "janus-frameworks" {
				continue;
			}
			let wanted = words.next();
			let p = packages
				.iter()
				.find(|p| p["name"].as_str() == Some(name) && wanted.is_none_or(|v| p["version"].as_str() == Some(v)))
				.ok_or("missing package")?;
			let locked = p["version"].as_str().ok_or("missing version")?.parse()?;
			jobs.push(Check {
				source: Source::Crates,
				name: name.into(),
				locked,
			});
		}
	}
	Ok(jobs)
}
pub(super) fn latest(name: &str) -> Result<Version> {
	let n = name.to_ascii_lowercase();
	let dir = match n.len() {
		1 | 2 => n.len().to_string(),
		3 => format!("3/{}", &n[..1]),
		_ => format!("{}/{}", &n[..2], &n[2..4]),
	};
	super::registry::stable(&get(&format!("https://index.crates.io/{dir}/{n}"))?)
}
