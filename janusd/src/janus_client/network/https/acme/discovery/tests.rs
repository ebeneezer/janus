// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn matching_lineage_only() {
	let ip = "192.168.4.2:8420".parse().unwrap();
	let host = "node.example.org";
	let names = |input| machine("NODE\n", input, ip);
	assert_eq!(machine("Node.Example.org\n", "", ip).unwrap(), host);
	let mapped = "192.168.4.2 Node.example.org node # secondary";
	assert_eq!(names(mapped).unwrap(), host);
	assert_eq!(names("192.168.4.3 node.example.org"), None);
	assert_eq!(names("127.0.0.1 node.example.org node.example.net"), None);
	assert_eq!(names("127.0.0.1 alias.example.org node"), None);
	let live = tempfile::tempdir().unwrap();
	let select = || lineage(live.path(), host.into());
	fs::create_dir(live.path().join("other.example.org")).unwrap();
	assert!(select().is_none());
	fs::create_dir(live.path().join(host)).unwrap();
	let pending = select().unwrap();
	assert!(pending.read().is_err());
	assert!(pending.fullchain.ends_with("node.example.org/fullchain.pem"));
	assert!(pending.privkey.ends_with("node.example.org/privkey.pem"));
}
