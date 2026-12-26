// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use rcgen::{CertificateParams, KeyPair};
mod issuance;
mod membership;

fn csr(p: &CertificateParams) -> String {
	p.serialize_request(&KeyPair::generate().unwrap())
		.unwrap()
		.pem()
		.unwrap()
}

fn names(s: &[&str]) -> CertificateParams {
	CertificateParams::new(s.iter().map(|n| n.to_string()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn reject_unsafe_names_and_extensions() {
	use rcgen::{BasicConstraints, ExtendedKeyUsagePurpose, IsCa, KeyUsagePurpose};
	for name in [
		"example.com",
		"*.localhost",
		"localhost.example",
		"8.8.8.8",
		"169.254.1.1",
		"100.63.255.255",
		"100.128.0.0",
		"0.0.0.0",
		"::",
		"::ffff:8.8.8.8",
		"2001:db8::1",
		"fe80::1",
	] {
		assert!(policy::parse(&csr(&names(&["localhost", name]))).is_err());
	}
	for count in [0, 65] {
		assert!(policy::parse(&csr(&names(&vec!["localhost"; count]))).is_err());
	}
	let mut p = names(&["127.0.0.1"]);
	p.extended_key_usages.push(ExtendedKeyUsagePurpose::ClientAuth);
	assert!(policy::parse(&csr(&p)).is_err());
	p.extended_key_usages.clear();
	p.key_usages.push(KeyUsagePurpose::KeyCertSign);
	assert!(policy::parse(&csr(&p)).is_err());
	p.key_usages.clear();
	p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
	assert!(policy::parse(&csr(&p)).is_err());
}

#[test]
fn verify_proof_of_possession() {
	let pem = csr(&names(&["localhost"]));
	assert!(policy::parse(&pem.repeat(2)).is_err());
	let mut bytes = x509_parser::pem::parse_x509_pem(pem.as_bytes()).unwrap().1.contents;
	*bytes.last_mut().unwrap() ^= 1;
	use base64::{Engine, engine::general_purpose::STANDARD};
	let pem = format!(
		"-----BEGIN CERTIFICATE REQUEST-----\n{}\n-----END CERTIFICATE REQUEST-----",
		STANDARD.encode(bytes)
	);
	assert!(policy::parse(&pem).is_err());
}
