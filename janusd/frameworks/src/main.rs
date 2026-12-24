// SPDX-License-Identifier: GPL-3.0-or-later
//! Standalone verification for Vite and explicit dependency checks.
use std::path::Path;
fn main() {
	let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
	let all = match std::env::args().nth(1).as_deref() {
		Some("--web") => false,
		None => true,
		_ => panic!("usage: janus-frameworks [--web]"),
	};
	if let Err(err) = janus_frameworks::check(&repo, all) {
		eprintln!("Dependency verification failed: {err}");
		std::process::exit(1)
	}
	println!("Direct dependency versions verified.");
}
