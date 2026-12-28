// SPDX-License-Identifier: GPL-3.0-or-later
//! Retire only the old Janus polling entry. Preserve unrelated cron jobs.
use super::{Path, Result};
use std::{fs, io::Write};

const ROOT: &str = "/etc/crontabs/root";
pub(super) fn remove() -> Result<Option<String>> {
	if !Path::new(ROOT).try_exists()? {
		return Ok(None);
	}
	let old = fs::read_to_string(ROOT)?;
	let mut keep = String::new();
	for line in old.split_inclusive('\n') {
		let body = line.trim();
		if body.starts_with('#') || !body.contains("/opt/janusd/janusd --update") {
			keep.push_str(line);
		} else {
			let cmd = body.split_whitespace().skip(5).collect::<Vec<_>>().join(" ");
			if !matches!(
				cmd.as_str(),
				"/opt/janusd/janusd --update" | "/opt/janusd/janusd --update 2>&1 | /usr/bin/logger -t janusd-update"
			) {
				return Err("Review the custom Janus cron entry before reinstalling.".into());
			}
		}
	}
	if old == keep {
		return Ok(None);
	}
	write(&keep)?;
	Ok(Some(old))
}
pub(super) fn write(text: &str) -> Result<()> {
	let mut tmp = tempfile::NamedTempFile::new_in("/etc/crontabs")?;
	tmp.write_all(text.as_bytes())?;
	tmp.as_file().sync_all()?;
	tmp.persist(ROOT)?;
	Ok(())
}
