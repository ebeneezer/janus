// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use std::{path::Path, time::Duration};

pub(super) const LIMIT: usize = 32 * 1024 * 1024;
pub(super) const MAX_BINARY: u64 = 100 * 1024 * 1024;

pub(super) async fn build(path: &Path) -> Result<u64> {
	let mut cmd = tokio::process::Command::new(path);
	let output = tokio::time::timeout(Duration::from_secs(5), cmd.arg("--help").kill_on_drop(true).output()).await??;
	if !output.status.success() {
		return Err("cannot identify executable".into());
	}
	let help = std::str::from_utf8(&output.stdout)?;
	let mut fields = help.split_whitespace();
	if fields.next() != Some("janusd") {
		return Err("unexpected executable".into());
	}
	let version = fields.next().ok_or("missing version")?;
	if version != env!("CARGO_PKG_VERSION") {
		return Err("binary version differs from package builder".into());
	}
	number(version)
}
pub(super) fn number(version: &str) -> Result<u64> {
	let mut values = version.split('.');
	let mut n = 0;
	for _ in 0..3 {
		let part = values.next().ok_or("incomplete version")?.parse::<u64>()?;
		if part >= 1 << 20 {
			return Err("release component out of range".into());
		}
		n = (n << 20) | part;
	}
	if values.next().is_some() {
		return Err("invalid release".into());
	}
	Ok(n)
}
#[test]
fn release_order() {
	assert_eq!(number("1.2.3").unwrap(), (1 << 40) + (2 << 20) + 3);
	for v in ["1.2", "1.2.3.4", "1.2.1048576", "1.-2.3"] {
		assert!(number(v).is_err())
	}
}
