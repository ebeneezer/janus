// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, Remote, Result, Value};
use std::time::Duration;
use tokio::time::timeout;

impl Remote {
	pub(crate) async fn call(&self, op: &Call) -> Result<Value> {
		let req = hyper::Request::post("/api/hive/state");
		timeout(Duration::from_secs(5), self.send(req, serde_json::to_vec(op)?)).await?
	}
}
impl Hub {
	/// Wake the owning queue only after a committed activation.
	pub(super) async fn query(&self, server: &str, q: Call) -> std::result::Result<Json<Value>, Code> {
		let (p, wake) = self.runner(server).ok_or(Code::SERVICE_UNAVAILABLE)?;
		let value = p.call(&q).await.map_err(|_| Code::BAD_GATEWAY)?;
		if value == true && matches!(q, Call::Save { activate: true, .. }) {
			wake.notify_one();
		}
		Ok(Json(value))
	}
}
