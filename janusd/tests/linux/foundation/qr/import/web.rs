// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn submit(n: &Node, pixels: &[u8], width: usize, authenticated: bool, jar: &Path, expected: u16) {
	assert_eq!(scan::post(n, "join", pixels, width, authenticated, Some(jar)), expected);
}

#[test]
#[ignore = "disposable HTTPS client, browser cookie and QR"]
fn authenticated_import() {
	let l = lab();
	let (server, key) = install(&l);
	let (w, img) = pixels(&key);
	let mut n = client(&l, "join.toml");
	let jar = tempfile::NamedTempFile::new().unwrap();
	let output = jar.path();
	submit(&n, &img, w, false, output, 401);
	submit(&n, &[0; 100], 40, true, output, 400);
	submit(&n, &[255; 1600], 40, true, output, 422);
	assert!(!l.text("join.toml").contains("cert.pem"));
	submit(&n, &img, w, true, output, 204);
	closed(&l, &server);
	n.hive_ca();
	n.bytes("GET", "api/client", None, 401);
	n.cookie = Some(jar);
	assert_eq!(n.get("client/peers"), json!(["one"]));
	assert!(l.text("join.toml").contains("paired = true"));
	let reject = tempfile::NamedTempFile::new().unwrap();
	submit(&n, &img, w, true, reject.path(), 409);
}
