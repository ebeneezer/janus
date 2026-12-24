// SPDX-License-Identifier: GPL-3.0-or-later
//! Borg 2.0.0b25 exposes the archive metadata in repo-list, and the
//! authenticated, decrypted item stream in dump-archive-items.
use super::{Archive, Inventory, Path, Result, Source, Value, command, hex, raw};
use std::process::Stdio;
mod dump;
mod inventory;
mod metadata;

impl Source {
	async fn modern_read(&self, work: &Path, args: &[&str]) -> Result<Vec<u8>> {
		let mut child = command::borg(work)?
			.env("BORG_REPO_PERMISSIONS", "read-only")
			.env_remove("BORG_STORE_CACHE")
			.arg("-r")
			.arg(&self.repo)
			.args(args)
			.arg("--show-version")
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()?;
		let data = command::read(&mut child, true).await;
		self.check()?;
		data
	}
}

fn digest(id: &str) -> Result<()> {
	if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
		return Err("inventory mismatch".into());
	}
	Ok(())
}
