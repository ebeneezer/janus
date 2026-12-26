// SPDX-License-Identifier: GPL-3.0-or-later
//! Release metadata checks shared by the package builders.
use std::{fs, path::Path};

pub(super) fn check(root: &Path, build: Option<u32>) -> super::Result<()> {
	let version = env!("CARGO_PKG_VERSION");
	let dir = root.join("manual");
	let tex = fs::read_to_string(dir.join("manual.tex"))?;
	let pdf = fs::read(dir.join("manual.pdf"))?;
	for (name, value) in [
		("JanusVersion", Some(version.to_owned())),
		("AndroidBuild", build.map(|n| n.to_string())),
	] {
		if let Some(value) = value {
			let cmd = format!(r"\newcommand{{\{name}}}{{{value}}}");
			let marker = format!("/{name} ({value})");
			if !tex.lines().any(|line| line == cmd) || !pdf.windows(marker.len()).any(|window| window == marker.as_bytes())
			{
				return Err(format!("manual does not match {name} {value}").into());
			}
		}
	}
	Ok(())
}
