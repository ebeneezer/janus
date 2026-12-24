// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Check, Result};
use std::io::Write;
use std::process::Command;
use std::{fs, path::Path};

/// Match the versions actually used by Vite to the lockfile checked by Cargo.
pub(super) fn finish(web: &Path, jobs: &[Check], embedding: bool) -> Result<()> {
	let path = web.join("dist/index.html");
	let mut entries = jobs
		.iter()
		.map(|dep| format!("{}@{}", dep.name, dep.locked))
		.collect::<Vec<_>>();
	entries.sort();
	let marker = format!("\n<!-- Janus direct dependencies: {} -->\n", entries.join(" "));
	if embedding {
		if !fs::read_to_string(path)?.ends_with(&marker) {
			return Err("embedded UI has different dependency versions. Run npm ci && npm run build in web/".into());
		}
	} else {
		for (command, args) in [
			("npm", &["run", "check"][..]),
			("./node_modules/.bin/vite", &["build"][..]),
		] {
			if !Command::new(command).args(args).current_dir(web).status()?.success() {
				return Err("UI build failed".into());
			}
		}
		fs::OpenOptions::new()
			.append(true)
			.open(path)?
			.write_all(marker.as_bytes())?;
	}
	Ok(())
}
