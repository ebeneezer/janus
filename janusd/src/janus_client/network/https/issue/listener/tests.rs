// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};

#[tokio::test]
async fn exclusive_proof_route_and_cleanup() {
	let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
	let addr = socket.local_addr().unwrap();
	let server = start(socket, "a-b_c", "challenge.reply").unwrap();
	for (method, path, status) in [
		("GET", "/.well-known/acme-challenge/a-b_c", 200),
		("GET", "/", 404),
		("POST", "/.well-known/acme-challenge/a-b_c", 404),
		("GET", "/.well-known/acme-challenge/a-b_c?extra", 404),
		("GET", "/.well-known/acme-challenge/other", 404),
	] {
		let mut stream = TcpStream::connect(addr).await.unwrap();
		let request = format!("{method} {path} HTTP/1.1\r\nHost: janus.test\r\n\r\n");
		stream.write_all(request.as_bytes()).await.unwrap();
		let mut response = String::new();
		stream.read_to_string(&mut response).await.unwrap();
		assert!(response.starts_with(&format!("HTTP/1.1 {status} ")));
		assert_eq!(response.ends_with("challenge.reply"), status == 200);
	}
	drop(server);
	tokio::task::yield_now().await;
	assert!(TcpListener::bind(addr).await.is_ok());
}

#[tokio::test]
async fn reject_non_token_characters() {
	let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
	assert!(start(socket, "../", "invalid").is_err());
}
