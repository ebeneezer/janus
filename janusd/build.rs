// SPDX-License-Identifier: GPL-3.0-or-later
use std::{env, fs, path::PathBuf};
fn main() {
	let dest = PathBuf::from(env::var_os("OUT_DIR").unwrap());
	// A missing input makes Cargo run the registry checks even on a warm cache.
	println!("cargo:rerun-if-changed={}", dest.join("verify-every-build").display());
	janus_frameworks::check(std::path::Path::new(".."), true)
		.unwrap_or_else(|err| panic!("Dependency verification failed: {err}"));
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
