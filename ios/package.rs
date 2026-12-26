// SPDX-License-Identifier: GPL-3.0-or-later
//! Bundle the Cargo product on an Apple runner. Never use a distribution identity.
use std::{env, fs, process::Command};
mod simulator;

fn run(cmd: &mut Command) {
	assert!(cmd.status().expect("tool failed").success(), "{cmd:?}");
}
fn main() {
	let target = env::var("IOS_TARGET").unwrap();
	let simulator = target.ends_with("-sim");
	let src = format!("janusd/target/{target}/debug/examples/janus-ios");
	let manifest = include_str!("../janusd/Cargo.toml");
	let version = manifest
		.lines()
		.find_map(|s| s.strip_prefix("version = "))
		.unwrap()
		.trim_matches('"');
	fs::create_dir("Janus.app").unwrap();
	fs::copy(src, "Janus.app/Janus").unwrap();
	let plist = "Janus.app/Info.plist";
	fs::copy("ios/Info.plist", plist).unwrap();
	for (k, v) in [
		("CFBundleShortVersionString", version.to_owned()),
		("CFBundleVersion", env::var("GITHUB_RUN_NUMBER").unwrap()),
		("MinimumOSVersion", env::var("IPHONEOS_DEPLOYMENT_TARGET").unwrap()),
	] {
		run(Command::new("plutil").args(["-insert", k, "-string", &v, plist]));
	}
	run(Command::new("plutil").args(["-lint", plist]));
	for (px, dest) in [("120", "Janus.app/Icon@2x.png"), ("180", "Janus.app/Icon@3x.png")] {
		run(Command::new("sips").args(["-Z", px, "docs/assets/janus-app-icon-256.png", "--out", dest]));
	}
	if simulator {
		run(Command::new("codesign").args(["--force", "--sign", "-", "Janus.app"]));
	}
	run(Command::new("ditto").args(["-c", "-k", "--keepParent", "Janus.app", "Janus.zip"]));
	if simulator {
		simulator::check();
	}
}
