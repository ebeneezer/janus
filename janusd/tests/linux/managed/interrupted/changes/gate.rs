// SPDX-License-Identifier: GPL-3.0-or-later
//! Hold admission without sending data or starting an importer.
use super::*;
use std::net::TcpStream;
use tokio_rustls::rustls::{
	ClientConfig, ClientConnection, RootCertStore, StreamOwned,
	pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};

/// Run the callback after admission and release the slot with an empty request.
pub(super) fn hold<T>(l: &Lab, server: &Node, work: impl FnOnce() -> T) -> T {
	let mut roots = RootCertStore::empty();
	roots
		.add(CertificateDer::from_pem_file(l.p("ca.pem")).unwrap())
		.unwrap();
	let cert = CertificateDer::from_pem_file(l.p("alice/cert.pem")).unwrap();
	let key = PrivateKeyDer::from_pem_file(l.p("alice/key.pem")).unwrap();
	let config = ClientConfig::builder_with_provider(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider().into())
		.with_safe_default_protocol_versions()
		.unwrap()
		.with_root_certificates(roots)
		.with_client_auth_cert(vec![cert], key)
		.unwrap();
	let socket = TcpStream::connect(&server.addr).unwrap();
	socket.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
	let name = socket.peer_addr().unwrap().ip().into();
	let client = ClientConnection::new(config.into(), name).unwrap();
	let mut tls = StreamOwned::new(client, socket);
	write!(
		tls,
		"POST /api/backup/sample HTTP/1.1\r\nHost: {}\r\nExpect: 100-continue\r\nTransfer-Encoding: chunked\r\n\r\n",
		server.addr
	)
	.unwrap();
	let mut ready = [0; 25];
	tls.read_exact(&mut ready).unwrap();
	assert_eq!(&ready, b"HTTP/1.1 100 Continue\r\n\r\n");
	let result = work();
	tls.write_all(b"0\r\n\r\n").unwrap();
	let mut status = [0; 12];
	tls.read_exact(&mut status).unwrap();
	assert_eq!(&status, b"HTTP/1.1 502");
	result
}
