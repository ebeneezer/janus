// SPDX-License-Identifier: GPL-3.0-or-later
//! Never change the host resolver or contact an external DNS server.
use super::*;

pub(super) fn isolated(test: &str) -> bool {
	const MARK: &str = "JANUS_DNS_TEST_CHILD";
	if std::env::var_os(MARK).is_none() {
		let mut child = Command::new("unshare");
		let exe = std::env::current_exe().unwrap();
		let status = child
			.args(["-Urnmfp", "--mount-proc", "--kill-child"])
			.arg(exe)
			.args(["--ignored", "--exact", test, "--nocapture"])
			.env(MARK, "1")
			.status()
			.unwrap();
		assert!(status.success());
		return true;
	}
	assert_eq!(std::process::id(), 1);
	assert_eq!(
		fs::read_to_string("/proc/self/uid_map")
			.unwrap()
			.split_whitespace()
			.nth(2),
		Some("1")
	);
	let mut hosts = tempfile::NamedTempFile::new().unwrap();
	writeln!(
		hosts,
		"127.0.0.1 localhost {HOSTNAME} alias.example.test deep.nested.example.test"
	)
	.unwrap();
	writeln!(hosts, "127.0.0.2 remote.example.test alias.example.test").unwrap();
	output(Command::new("mount").arg("--bind").arg(hosts.path()).arg("/etc/hosts"));
	output(Command::new("ip").args(["link", "set", "lo", "up"]));
	false
}
