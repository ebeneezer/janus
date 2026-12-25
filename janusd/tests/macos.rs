// SPDX-License-Identifier: GPL-3.0-or-later
//! Exercise only fresh, disposable GitHub-hosted macOS machines.
#![cfg(target_os = "macos")]
use std::{env, fs, os::unix::fs::MetadataExt, process::Command};
const PLIST: &str = "/Library/LaunchDaemons/io.github.ebeneezer.janusd.plist";
const LINK: &str = "/etc/janusd.toml";
const DATA: &str = "/etc/janusd.d/janusd.toml";

fn sudo(args: &[&str]) -> bool {
	Command::new("/usr/bin/sudo")
		.arg("-n")
		.args(args)
		.status()
		.unwrap()
		.success()
}

#[test]
#[ignore = "requires a clean GitHub-hosted macOS runner with sudo"]
fn system_jobs() {
	assert_eq!(env::var("RUNNER_ENVIRONMENT").unwrap(), "github-hosted");
	let user = nix::unistd::User::from_uid(nix::unistd::Uid::current())
		.unwrap()
		.unwrap()
		.name;
	let bin = env::var("JOB_BINARY").unwrap();
	for (role, option, port) in [("client", "--local", 8420), ("server", "test", 8421)] {
		assert!(fs::symlink_metadata(LINK).is_err());
		let install = [bin.as_str(), "--bootstrap", role, &user, option];
		assert!(sudo(&install));
		let m = fs::metadata(LINK).unwrap();
		assert_eq!(m.mode() & 0o777, 0o600);
		assert_eq!(m.uid(), nix::unistd::Uid::current().as_raw());
		assert!(sudo(&install));
		assert_eq!(m.ino(), fs::metadata(LINK).unwrap().ino());
		let url = format!("http://127.0.0.1:{port}/api/{role}");
		let output = Command::new("/usr/bin/curl").args(["-fsS", &url]).output().unwrap();
		let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
		assert_eq!(json["profile"], role);
		assert!(sudo(&["/bin/launchctl", "bootout", "system", PLIST]));
		assert!(sudo(&["/bin/rm", PLIST, LINK, DATA, "/opt/janusd/janusd"]));
		assert!(sudo(&["rmdir", "/etc/janusd.d", "/opt/janusd"]));
	}
}
