// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use x509_parser::parse_x509_certificate;

#[test]
fn sign_with_persisted_constrained_root() {
	let ca = authority::generate(b"test key").unwrap();
	let mut doc = toml_edit::DocumentMut::new();
	doc["name"] = toml_edit::value("one");
	doc["web_ca"] = toml_edit::Item::Table(toml_edit::ser::to_document(&ca).unwrap().into_table());
	assert!(!doc.to_string().contains("PRIVATE KEY"));
	let cfg = Server::parse(&doc.to_string()).unwrap();
	assert!(cfg.web_ca.as_ref() == Some(&ca));
	let WebCa::Issuer { root, key, .. } = cfg.web_ca.unwrap() else {
		panic!()
	};
	let params = names(&[
		"localhost",
		"::1",
		"127.0.0.1",
		"192.168.10.8",
		"10.10.2.3",
		"172.20.1.1",
		"100.64.1.1",
		"fd7a:115c:a1e0::12",
	]);
	let req = policy::parse(&csr(&params)).unwrap();
	let pem = authority::sign(&root, &key, req, b"test key").unwrap();
	let roots = tls::decode(root.as_bytes()).unwrap();
	let ca = parse_x509_certificate(&roots[0]).unwrap().1;
	assert!(ca.name_constraints().unwrap().unwrap().critical);
	let chain = tls::decode(pem.as_bytes()).unwrap();
	let leaf = parse_x509_certificate(&chain[0]).unwrap().1;
	leaf.verify_signature(Some(ca.public_key())).unwrap();
	let dates = leaf.validity();
	assert_eq!(dates.not_after.timestamp() - dates.not_before.timestamp(), 90 * 86400);
	assert!(!leaf.is_ca());
	let eku = leaf.extended_key_usage().unwrap().unwrap().value;
	assert!(eku.server_auth && !eku.client_auth);
	assert_eq!(
		leaf
			.subject_alternative_name()
			.unwrap()
			.unwrap()
			.value
			.general_names
			.len(),
		8
	);
}
