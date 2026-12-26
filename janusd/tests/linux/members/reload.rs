// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::io::BufRead;

#[test]
#[ignore = "live mTLS with disposable credentials"]
fn selective_disconnect_on_external_removal() {
	let l = Lab::new();
	l.identities();
	let original = "name='one'\n[clients]\nalice='127.0.0.1'\n";
	let pem = l.text("bob/cert.pem");
	l.write(
		server::CONFIG,
		format!("{original}bob='127.0.0.1'\n[members]\nbob='''{pem}'''\n"),
	);
	let server = l.start("one", server::CONFIG, port(), false);
	let mut alice = session::pending(&l, &server, "alice");
	let mut bob = session::pending(&l, &server, "bob");
	l.replace(server::CONFIG, original);
	until(6, || {
		l.config().contains("revoked") && !allowed(&l, &server, "bob", "127.0.0.1")
	});
	assert!(match bob.read(&mut [0u8]) {
		Ok(n) => n == 0,
		Err(e) => matches!(
			e.kind(),
			std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::ConnectionReset
		),
	});
	alice.get_mut().write_all(b"{}").unwrap();
	alice.get_mut().flush().unwrap();
	let mut line = String::new();
	alice.read_line(&mut line).unwrap();
	assert!(line.starts_with("HTTP/1.1 422"), "{line}");
}

#[test]
#[ignore = "isolated IPv4-mapped loopback listener"]
fn empty_binding_never_exposes_plaintext() {
	let l = Lab::new();
	l.identities();
	l.write(server::CONFIG, "name='one'");
	// Exercise the non-loopback branch entirely inside the loopback network.
	let addr = port();
	let mapped = addr.replace("127.0.0.1", "[::ffff:127.0.0.1]");
	let server = l.start("one", server::CONFIG, mapped, false);
	let url = format!("http://{addr}/api/health");
	let result = l
		.cmd("curl")
		.args(["-q", "-s", "--noproxy", "*", "-m", "3", &url])
		.output()
		.unwrap();
	assert!(!result.status.success());
	assert!(result.stdout.is_empty());
	drop(server);
}
