// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

pub(super) fn verify(n: &Node, pem: &str) {
	let der = rustls_pemfile::certs(&mut pem.as_bytes()).next().unwrap().unwrap();
	let (_, root) = x509_parser::parse_x509_certificate(&der).unwrap();
	assert!(root.is_ca());
	let html = String::from_utf8(output(&mut n.web("--web-bootstrap"))).unwrap();
	assert!(html.starts_with("<!doctype html>"));
	assert!(html.contains("download=\"Janus-CA.cer\""));
	assert!(html.contains(&format!(
		"data:application/pkix-cert;base64,{}\"",
		STANDARD.encode(&der)
	)));
	assert!(!html.contains("PRIVATE KEY"));
	let mut req = n.curl();
	let headers = tempfile::NamedTempFile::new().unwrap();
	let data = output(
		req.args(["-sfS", "--noproxy", "*", "-m", "5", "-D"])
			.arg(headers.path())
			.arg(format!("https://{}/{CA}", n.addr)),
	);
	assert_eq!(data.as_slice(), der.as_ref());
	let text = fs::read_to_string(headers.path()).unwrap().to_ascii_lowercase();
	for line in [
		"content-type: application/pkix-cert",
		"content-disposition: attachment; filename=\"janus-ca.cer\"",
		"cache-control: no-store",
	] {
		assert!(text.lines().any(|v| v == line), "{line}");
	}
	assert_eq!(n.get("client/https")["provider"], "Janus Hive");
}
