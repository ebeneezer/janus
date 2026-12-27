// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
use std::os::unix::fs::PermissionsExt;

pub(super) fn protect(l: &Lab) {
	fs::set_permissions(l.p("fullchain.pem"), fs::Permissions::from_mode(0o644)).unwrap();
	fs::set_permissions(l.p("privkey.pem"), fs::Permissions::from_mode(0o600)).unwrap()
}
pub(super) fn start(l: &Lab) -> (Node, String) {
	let mut root = CertificateParams::default();
	root.distinguished_name.push(rcgen::DnType::CommonName, "Fixture Root");
	root.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
	let key = KeyPair::generate().unwrap();
	let mut ca = tempfile::NamedTempFile::new().unwrap();
	ca.write_all(root.self_signed(&key).unwrap().pem().as_bytes()).unwrap();
	let issuer = Issuer::new(root, key);
	let make = |cert: &str, pubkey: &str| {
		let key = KeyPair::generate().unwrap();
		let params = CertificateParams::new(vec!["*.example.test".into()]).unwrap();
		l.write(cert, params.signed_by(&key, &issuer).unwrap().pem());
		l.write(pubkey, key.public_key_pem());
		key.serialize_pem()
	};
	l.write("privkey.pem", make("fullchain.pem", "one.pub"));
	protect(l);
	let next = make("next.pem", "two.pub");
	let base = l.base();
	l.write(
		"client.toml",
		format!("[acme]\nhost='{HOSTNAME}'\nfullchain='{base}/fullchain.pem'\nprivkey='{base}/privkey.pem'"),
	);
	let addr = port();
	let child = l
		.daemon("", "client.toml")
		.env("SSL_CERT_FILE", ca.path())
		.args(["--client", "--bind", &addr])
		.spawn()
		.unwrap();
	(
		Node {
			addr,
			ca: Some(ca),
			cookie: None,
			child,
		},
		next,
	)
}
