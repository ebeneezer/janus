// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "disposable TLS peers, SQLite and curl"]
fn proof_and_replay() {
	let l = Lab::new();
	l.identities();
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let addr = port();
	l.write(
		server::CONFIG,
		format!(
			"name='one'\nbind='{addr}'\n[clients]\nalice='127.0.0.1'\n[database]\nbackend='sqlite'\ncatalog='{}/test.sqlite3'\n",
			l.base()
		),
	);
	let server = l.start("one", server::CONFIG, addr, false);
	let member = l.client("alice", "one", &server.addr);
	let fresh = |cfg: &str| l.start("", cfg, port(), true);
	l.write("mobile.toml", "");
	let n = fresh("mobile.toml");
	let invite = || member.post("client/invite", &json!("one"));
	let stale = invite();
	let key = invite();
	n.expect("POST", "client/join", &stale, 400);
	assert_eq!(n.get(PEERS), json!([]));
	n.expect("POST", "client/join", &key, 204);
	assert_eq!(n.get(PEERS), json!(["one"]));
	let data = l.text("mobile.toml");
	assert!(!data.contains("pending"));
	assert!(!data.contains(key.as_str().unwrap()));
	drop(n);
	let other = fresh("empty.toml");
	other.expect("POST", "client/join", &key, 400);
	assert_eq!(other.get(PEERS), json!([]));
	let resumed = fresh("mobile.toml");
	assert_eq!(resumed.get(PEERS), json!(["one"]));
	assert!(resumed.get("client/workspace").is_null());
}
