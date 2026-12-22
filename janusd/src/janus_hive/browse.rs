// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, Remote, Result, Value};
use std::time::Duration;
use tokio::time::timeout;

impl Remote {
	pub(super) async fn call(&self, op: &Call) -> Result<Value> {
		let req = hyper::Request::post("/api/hive/state");
		timeout(Duration::from_secs(5), self.send(req, serde_json::to_vec(op)?)).await?
	}
}
impl Hub {
	pub(super) fn pick(&self, server: &str) -> std::result::Result<Remote, Code> {
		self.links.get(server).cloned().ok_or(Code::SERVICE_UNAVAILABLE)
	}
	pub(super) async fn query(&self, server: &str, q: Call) -> std::result::Result<Json<Value>, Code> {
		self
			.pick(server)?
			.call(&q)
			.await
			.map(Json)
			.map_err(|_| Code::BAD_GATEWAY)
	}
}
