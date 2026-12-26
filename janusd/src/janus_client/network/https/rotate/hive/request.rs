// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use serde_json::json;
use tokio::time::timeout;
pub(in super::super) const WAIT: &str = "Waiting for the Hive certificate authority.";
const MISMATCH: &str = "Hive root changed. Check the issuing server.";
pub(super) async fn obtain(h: &Hub, pin: &str, name: &str, key: String, csr: String) -> Check<Certificate> {
	let body = json!({"csr":csr}).to_string().into_bytes();
	for server in h.names() {
		let Some(p) = h.peer(&server) else { continue };
		let req = p.send(hyper::Request::post("/api/hive/web-cert"), body.clone());
		let Ok(Ok(reply)) = timeout(Duration::from_secs(8), req).await else {
			continue;
		};
		let root = reply["root"].as_str().ok_or(INVALID)?;
		let leaf = reply["cert"].as_str().ok_or(INVALID)?;
		let pair = Certificate {
			name: name.into(),
			chain: format!("{leaf}\n{root}"),
			key,
			local: true,
		};
		let tls = pair.load().map_err(|_| INVALID)?;
		let current = tls.root.as_deref().ok_or(INVALID)?;
		if !pin.is_empty() && current != pin {
			return Err(MISMATCH);
		}
		return Ok(pair);
	}
	Err(WAIT)
}
