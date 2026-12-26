// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared helpers for borg stub tests (temp dirs, executable stubs).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
/// Drop the directory and its executable stubs when the test finishes.
pub struct Scratch(tempfile::TempDir);
impl std::ops::Deref for Scratch {
	type Target = Path;
	fn deref(&self) -> &Path {
		self.0.path()
	}
}
/// Own one private directory per invocation.
pub fn temp_dir(name: &str) -> Scratch {
	Scratch(
		tempfile::Builder::new()
			.prefix(&format!("janus-borg-test-{name}-"))
			.tempdir()
			.expect("temp dir"),
	)
}

/// Writes an executable stub script with the given body.
pub fn stub_bor(dir: &Path, name: &str, body: &str) -> PathBuf {
	let path = dir.join(name);
	let mut f = fs::File::create(&path).expect("create stub");
	f.write_all(body.as_bytes()).expect("write stub");
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
	}
	path
}

/// Body of a stub that sleeps forever and exits 0 on TERM.
// Used by a subset of the test binaries linking this module.
#[allow(dead_code)]
pub fn sleep_stub_body() -> &'static str {
	"#!/bin/sh\ntrap 'exit 0' TERM\necho ready\nwhile true; do sleep 0.05; done\n"
}
