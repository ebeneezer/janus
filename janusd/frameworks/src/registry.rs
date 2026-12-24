// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::process::Command;
pub(super) fn get(url: &str) -> Result<String> {
	let out = Command::new("curl")
		.args([
			"-q",
			"--proto",
			"=https",
			"--fail",
			"--silent",
			"--show-error",
			"--compressed",
			"--max-time",
			"15",
			"--retry",
			"1",
			"--max-filesize",
			"16777216",
			url,
		])
		.output()?;
	if !out.status.success() {
		return Err(format!("registry unavailable: {}", String::from_utf8_lossy(&out.stderr)).into());
	}
	Ok(String::from_utf8(out.stdout)?)
}

pub(super) fn stable(index: &str) -> Result<semver::Version> {
	let mut best = None;
	for line in index.lines() {
		let row: serde_json::Value = serde_json::from_str(line)?;
		if row["yanked"].as_bool().ok_or("missing yanked flag")? {
			continue;
		}
		let v = semver::Version::parse(row["vers"].as_str().ok_or("missing release")?)?;
		if v.pre.is_empty() && best.as_ref().is_none_or(|prior| v.cmp_precedence(prior).is_gt()) {
			best = Some(v);
		}
	}
	best.ok_or_else(|| "no stable version available".into())
}
