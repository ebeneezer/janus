// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Transport};
use hyper::{Request, header::HeaderValue};
use serde_json::Value;

/// Restrict bearer credentials to the Cloudflare zone endpoint.
pub(super) struct Zone {
	url: String,
	token: HeaderValue,
	http: Transport,
}

fn valid(id: &str) -> bool {
	id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit())
}

impl Zone {
	/// Reject path injection before constructing any request.
	pub(super) fn new(zone: &str, secret: &str) -> Result<Self> {
		if !valid(zone) || secret.is_empty() {
			return Err("invalid Cloudflare credentials".into());
		}
		let mut token = HeaderValue::from_str(&format!("Bearer {secret}"))?;
		token.set_sensitive(true);
		Ok(Self {
			url: format!("https://api.cloudflare.com/client/v4/zones/{zone}/dns_records"),
			token,
			http: Transport::new()?,
		})
	}

	async fn send(&self, method: &str, data: Vec<u8>) -> Result<Value> {
		let req = Request::builder()
			.method(method)
			.uri(&self.url)
			.header("Authorization", &self.token)
			.header("Content-Type", "application/json")
			.body(data.into())?;
		let out = self.http.json(req).await?;
		if out["success"] != true {
			return Err("DNS operation rejected".into());
		}
		Ok(out)
	}

	/// Create a new TXT record without touching concurrent challenges.
	pub(super) async fn create(&mut self, data: Value) -> Result<()> {
		let reply = self.send("POST", serde_json::to_vec(&data)?).await?;
		let id = reply["result"]["id"]
			.as_str()
			.filter(|v| valid(v))
			.ok_or("no DNS record id")?;
		self.url.push('/');
		self.url.push_str(id);
		Ok(())
	}

	/// Only invoked after a successful creation and record ID check.
	pub(super) async fn delete(&self) -> Result<()> {
		self.send("DELETE", vec![]).await?;
		Ok(())
	}
}
