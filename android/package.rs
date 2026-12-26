// SPDX-License-Identifier: GPL-3.0-or-later
//! Assemble and independently sign an arm64 preview. Run from janusd/.
use std::{env, fs, path::Path, process::Command};

#[path = "bridge.rs"]
mod janus_bridge;
#[path = "../packaging/update/manual.rs"]
mod manual;
#[path = "src/ota.rs"]
mod ota;
mod sign;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn run(program: &str, dir: &Path, args: &[&str]) -> Result<()> {
	if !Command::new(program).current_dir(dir).args(args).status()?.success() {
		return Err(format!("{program} failed").into());
	}
	Ok(())
}

fn main() -> Result<()> {
	let code = env::args().nth(1).ok_or("expected versionCode")?.parse::<u32>()?;
	if !(1..=2_100_000_000).contains(&code) {
		return Err("invalid versionCode".into());
	}
	let dir = tempfile::tempdir()?;
	let d = dir.path();
	let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("no root")?;
	manual::check(repo, Some(code))?;
	let xml = repo.join("android");
	fs::create_dir_all(d.join("res/drawable"))?;
	fs::create_dir_all(d.join("res/xml"))?;
	fs::copy(
		repo.join("docs/assets/janus-app-icon-256.png"),
		d.join("res/drawable/janus.png"),
	)?;
	fs::copy(xml.join("res/xml/network.xml"), d.join("res/xml/network.xml"))?;
	fs::copy(xml.join("AndroidManifest.xml"), d.join("AndroidManifest.xml"))?;
	let lib = "lib/arm64-v8a/libjanus_android.so";
	fs::create_dir_all(d.join("lib/arm64-v8a"))?;
	fs::copy(
		"target/aarch64-linux-android/preview/examples/libjanus_android.so",
		d.join(lib),
	)?;
	janus_bridge::compile(d)?;
	sign::link(d, code)?;
	run("zip", d, &["-0q", "app.apk", lib, "classes.dex"])?;
	run("zipalign", d, &["-P", "16", "4", "app.apk", "aligned.apk"])?;
	sign::package(d, code)
}
