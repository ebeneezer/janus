// SPDX-License-Identifier: GPL-3.0-or-later
//! Identify the actual binary before signing or swapping.
use super::Result;
use std::path::Path;
pub(super) async fn identify(path: &Path) -> Result<&'static [u8]> {
	let mut cmd = tokio::process::Command::new(path);
	let out = tokio::time::timeout(
		std::time::Duration::from_secs(5),
		cmd.arg("--release-target").kill_on_drop(true).output(),
	)
	.await??;
	if out.status.success() {
		match out.stdout.as_slice() {
			b"gnu\n" => return Ok(super::platform::GNU),
			b"musl\n" => return Ok(super::platform::MUSL),
			_ => {}
		}
	}
	Err("unknown executable platform".into())
}
