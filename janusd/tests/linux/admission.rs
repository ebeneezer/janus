// SPDX-License-Identifier: GPL-3.0-or-later
mod direct;
mod endpoint;
use super::*;
const PEERS: &str = "client/peers";
#[test]
#[ignore = "isolated loopback credentials only"]
fn join_reconnect_replay() {
	let l = Lab::database();
	let servers = l.hive(true);
	let a = l.client("alice", "one", &servers.0.addr);
	let fresh = |cfg: &str| l.start("", cfg, port(), true);
	l.write("new.toml", "");
	let n = fresh("new.toml");
	assert_eq!(n.get(PEERS), json!([]));
	assert!(n.get("client/workspace").is_null());
	let key = a.post("client/invite", &json!("one"));
	n.expect("POST", "client/join", &key, 204);
	assert_eq!(n.get(PEERS)[0], "one");
	until(50, || n.get(PEERS) == json!(["one", "two"]));
	drop(n);
	let resumed = fresh("new.toml");
	assert_eq!(resumed.get(PEERS), json!(["one", "two"]));
	assert!(resumed.get("client/workspace").is_null());
	let other = fresh("empty.toml");
	other.expect("POST", "client/join", &key, 400);
	assert_eq!(other.get(PEERS), json!([]));
}
