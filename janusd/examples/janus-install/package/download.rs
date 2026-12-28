// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{Result, VERSION, command, version::LIMIT};
use std::{fs::File, path::Path};
pub(super) fn fetch(abi: &str, path: &Path) -> Result<()> {
	let url = format!("https://github.com/ebeneezer/janus/releases/download/v{VERSION}/janusd-linux-x86_64-{abi}.janus");
	let status = command("curl")
		.args([
			"--disable",
			"--fail",
			"--location",
			"--proto",
			"=https",
			"--proto-redir",
			"=https",
			"--max-time",
			"180",
			"--retry",
			"2",
			"--max-filesize",
			&LIMIT.to_string(),
			&url,
		])
		.stdout(File::create_new(path)?)
		.status()?;
	if !status.success() {
		return Err("Package download failed.".into());
	}
	Ok(())
}
