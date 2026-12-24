// SPDX-License-Identifier: GPL-3.0-or-later
use std::{env, fs, path::PathBuf};
fn main() {
	if env::var("PROFILE").as_deref() == Ok("release") {
		for input in [
			"src",
			"examples",
			"tests",
			"Cargo.lock",
			"Cargo.toml",
			"../packaging/update",
			"../web/package-lock.json",
			"../web/package.json",
		] {
			println!("cargo:rerun-if-changed={input}");
		}
		println!("cargo:rerun-if-env-changed=JANUS_RECHECK");
		janus_frameworks::check(std::path::Path::new(".."), true)
			.unwrap_or_else(|err| panic!("Dependency verification failed: {err}"));
	}
	let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap());
	for (src, name) in [
		("../web/dist/index.html", "index"),
		("../docs/assets/janus-app-icon-256.png", "icon"),
	] {
		println!("cargo:rerun-if-changed={src}");
		let bytes = fs::read(src).unwrap_or_else(|_| {
			assert_ne!(
				env::var("PROFILE").unwrap(),
				"release",
				"Build web/ with npm run build first"
			);
			Vec::new()
		});
		fs::write(dest.join(name), bytes).unwrap();
	}
}
