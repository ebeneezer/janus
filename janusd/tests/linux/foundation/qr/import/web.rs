// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn submit(n: &Node, pixels: &[u8], width: usize, authenticated: bool, jar: &std::path::Path, expected: u16) {
	let mut curl = if authenticated {
		n.curl()
	} else {
		let mut c = n.anonymous();
		c.args(["-H", &format!("Origin: https://{}", n.addr)]);
		c
	};
	let url = format!("https://{}/api/client/join/qr?width={width}&height={width}", n.addr);
	let mut child = curl
		.arg("--cookie-jar")
		.arg(jar)
		.args([
			"-sS",
			"--noproxy",
			"*",
			"-m",
			"30",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			"-H",
			"Content-Type: application/octet-stream",
			"-H",
			"Expect: 100-continue",
			"--data-binary",
			"@-",
			&url,
		])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	child.stdin.take().unwrap().write_all(pixels).unwrap();
	let out = child.wait_with_output().unwrap();
	assert!(out.status.success());
	assert_eq!(out.stdout, expected.to_string().as_bytes());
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
