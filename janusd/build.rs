// SPDX-License-Identifier: GPL-3.0-or-later
use std::{env, fs, path::PathBuf};
fn main() {
	// The packager and the native client must use the same namespace as Android.
	let manifest = include_str!("../android/AndroidManifest.xml");
	let package = manifest
		.split_ascii_whitespace()
		.find_map(|attr| attr.strip_prefix("package=\""))
		.and_then(|value| value.split_once('"'))
		.map(|(id, _)| id)
		.expect("missing Android application ID");
	println!("cargo:rustc-env=JANUS_ANDROID_ID={package}");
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
