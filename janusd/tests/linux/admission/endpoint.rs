// SPDX-License-Identifier: GPL-3.0-or-later
//! The DNS route can differ from the address covered by an existing server certificate.
use super::*;
#[test]
#[ignore = "disposable IPv6 loopback, SQLite and TLS"]
fn separate_locator_and_identity() {
	let l = Lab::new();
	l.identities();
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let reference = port();
	let bind = reference.replace("127.0.0.1", "[::1]");
	l.write(server::CONFIG,format!("name='one'\nbind='{reference}'\n[clients]\nalice='127.0.0.1'\n[database]\nbackend='sqlite'\ncatalog='{}/endpoint.sqlite3'\n",l.base()));
	let _server = l.start("one", server::CONFIG, bind, false);
	l.write(
		"roam.toml",
		format!("[servers]\none='{reference}'\n[identity]\n'dns:one'='localhost.'\n"),
	);
	let n = l.start("alice", "roam.toml", port(), true);
	assert!(n.get("client/workspace").is_null());
	let key = n.post("client/invite", &json!("one"));
	use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
	let mut ticket: V = serde_json::from_slice(&B64.decode(key.as_str().unwrap()).unwrap()).unwrap();
	ticket["host"] = json!("localhost.");
	let key = json!(B64.encode(serde_json::to_vec(&ticket).unwrap()));
	l.write("new.toml", "");
	let phone = l.start("", "new.toml", port(), true);
	phone.expect("POST", "client/join", &key, 204);
	assert!(phone.get("client/workspace").is_null());
	assert!(l.text("new.toml").contains("dns:one"));
}
