// SPDX-License-Identifier: GPL-3.0-or-later
//! Check the release manual without requiring TeX on runtime targets.
#[path = "../../packaging/update/manual.rs"]
mod manual;

use std::{fs, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[test]
fn matches_release() -> Result<()> {
	manual::check(Path::new(".."), None)
}

#[test]
#[ignore = "requires the release host's pdfLaTeX installation"]
fn matches_sources() -> Result<()> {
	let out = tempfile::tempdir()?;
	for pass in 1..=2 {
		let result = Command::new("pdflatex")
			.current_dir("../manual")
			.args(["-halt-on-error", "-no-shell-escape", "-interaction=nonstopmode"])
			.arg(format!("-output-directory={}", out.path().display()))
			.arg("manual.tex")
			.output()?;
		let log = String::from_utf8_lossy(&result.stdout);
		assert!(result.status.success(), "{log}");
		if pass == 2 {
			for issue in ["Warning:", "Overfull", "Underfull"] {
				assert!(!log.contains(issue), "{log}");
			}
		}
	}
	let pdf = fs::read(out.path().join("manual.pdf"))?;
	assert!(
		pdf == fs::read("../manual/manual.pdf")?,
		"Rebuild and review manual.pdf"
	);
	Ok(())
}
