// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "pre-provisioned TLS identities, OpenSSL and curl"]
fn enrolled_with_private_leaf() {
	let l = Lab::new();
	l.identities();
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	l.write(server::CONFIG, "name='one'\n[clients]\nalice='127.0.0.1'\n");
	let server = l.start("one", server::CONFIG, port(), false);
	let old = l.unpaired(FIRST);
	let leaf = renewal::leaf(&old);
	let addr = old.addr.clone();
	drop(old);

	// Older clients kept a private web certificate alongside pre-provisioned mTLS.
	let mut cfg = l.text(FIRST).parse::<toml_edit::DocumentMut>().unwrap();
	cfg.remove("tls_state");
	cfg["servers"]["one"] = toml_edit::value(server.addr.clone());
	l.write(FIRST, cfg.to_string());
	let start = || l.start("alice", FIRST, addr.clone(), true);
	let mut next = start();
	let ca = next.hive_ca();
	assert_ne!(leaf, renewal::leaf(&next));
	assert_eq!(next.get(HOST)["host"]["name"], "one");
	download::verify(&next, &ca);
	let cookie = next.cookie.take();
	let issued = renewal::leaf(&next);
	drop(next);

	let mut resumed = start();
	resumed.cookie = cookie;
	assert_eq!(ca, resumed.hive_ca());
	assert_eq!(issued, renewal::leaf(&resumed));
	assert_eq!(resumed.get("client/peers"), json!(["one"]));
}
