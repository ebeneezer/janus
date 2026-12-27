// SPDX-License-Identifier: GPL-3.0-or-later
//! Standalone verification for Vite and explicit dependency checks.
fn main() {
	// The cached executable may have been compiled in another release tree.
	let cwd = std::env::current_dir().expect("missing working directory");
	let repo = cwd
		.ancestors()
		.find(|p| p.join("janusd/frameworks/Cargo.toml").is_file() && p.join("web/package.json").is_file())
		.expect("run from a Janus worktree");
	let all = match std::env::args().nth(1).as_deref() {
		Some("--web") => false,
		None => true,
		_ => panic!("usage: janus-frameworks [--web]"),
	};
	if let Err(err) = janus_frameworks::check(repo, all) {
		eprintln!("Dependency verification failed: {err}");
		std::process::exit(1)
	}
	println!("Direct dependency versions verified.");
}
