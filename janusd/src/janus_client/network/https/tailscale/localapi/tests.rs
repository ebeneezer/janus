// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn reply(status: &str, body: &str) -> Result<Bytes> {
	let (client, mut server) = UnixStream::pair()?;
	let respond = async {
		let mut buf = Vec::new();
		while !buf.ends_with(b"\r\n\r\n") {
			buf.push(server.read_u8().await.unwrap());
		}
		let req = String::from_utf8(buf).unwrap().to_lowercase();
		assert!(req.starts_with("get /localapi/v0/cert/client.tail.test?type=pair http/1.1\r\n"));
		assert!(req.contains("\r\nhost: local-tailscaled.sock\r\n"));
		let msg = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
		server.write_all(msg.as_bytes()).await.unwrap();
		server.shutdown().await.unwrap();
	};
	let ((), result) = tokio::join!(respond, request(client, "cert/client.tail.test?type=pair"));
	result
}

#[tokio::test]
async fn pair_is_private_and_bounded() {
	use super::super::{super::certificate, pair};
	let fixture = certificate::private("127.0.0.1:8420".parse().unwrap()).unwrap();
	let data = format!("{}{}", fixture.key, fixture.chain);
	let response = reply("200 OK", &data).await.unwrap();
	let host = "client.tail.test";
	let result = pair(host, std::str::from_utf8(&response).unwrap()).unwrap();
	assert!(!result.local && result.name == host && result.chain == fixture.chain && result.key == fixture.key);
	assert!(pair(host, &fixture.chain).is_err());
	assert!(pair(host, &data.repeat(2)).is_err());
	assert!(reply("200 OK", &"x".repeat(65537)).await.is_err());
	let error = reply("403 Forbidden", "sensitive").await.unwrap_err();
	assert!(!error.to_string().contains("sensitive"));
}
