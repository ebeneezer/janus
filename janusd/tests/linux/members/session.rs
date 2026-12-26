// SPDX-License-Identifier: GPL-3.0-or-later
//! A partial body keeps the authenticated request active across an epoch change.
use super::*;
use std::{io::BufRead, net::TcpStream};
use tokio_rustls::rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned, crypto::aws_lc_rs};

type Pending = std::io::BufReader<StreamOwned<ClientConnection, TcpStream>>;
pub(super) fn pending(l: &Lab, server: &Node, who: &str) -> Pending {
	let file = |p: &str| std::io::BufReader::new(fs::File::open(l.p(p)).unwrap());
	let cert = |path: &str| rustls_pemfile::certs(&mut file(path)).next().unwrap().unwrap();
	let mut roots = RootCertStore::empty();
	roots.add(cert("ca.pem")).unwrap();
	let key = rustls_pemfile::private_key(&mut file(&format!("{who}/key.pem")))
		.unwrap()
		.unwrap();
	let cfg = ClientConfig::builder_with_provider(aws_lc_rs::default_provider().into())
		.with_safe_default_protocol_versions()
		.unwrap()
		.with_root_certificates(roots)
		.with_client_auth_cert(vec![cert(&format!("{who}/cert.pem"))], key)
		.unwrap();
	let tcp = TcpStream::connect(&server.addr).unwrap();
	tcp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
	let tls = ClientConnection::new(cfg.into(), tcp.peer_addr().unwrap().ip().into()).unwrap();
	let mut sock = StreamOwned::new(tls, tcp);
	sock.write_all(b"PUT /api/host HTTP/1.1\r\nHost: test\r\nContent-Type: application/json\r\nExpect: 100-continue\r\nContent-Length: 2\r\n\r\n").unwrap();
	sock.flush().unwrap();
	let mut stream = std::io::BufReader::new(sock);
	let mut lines = String::new();
	stream.read_line(&mut lines).unwrap();
	stream.read_line(&mut lines).unwrap();
	assert_eq!(lines, "HTTP/1.1 100 Continue\r\n\r\n");
	stream
}
