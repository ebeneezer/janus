// SPDX-License-Identifier: GPL-3.0-or-later
//! Each enrolled server has an independent poll loop. Leases are stored on the server.
mod api;
pub(crate) mod backup;
mod claims;
mod cron;
mod link;
mod live;
mod meter;
mod output;
mod queue;
mod receive;
mod schedule;
mod target;
#[cfg(test)]
mod tests;
mod throughput;
mod unpack;
mod worker;
use crate::janus_catalog::transport::Remote;
use crate::janus_definition::{Action, Definition};
use crate::janus_hive::{Call, Hub};
use meter::Meter;
use serde_json::{Value, json};
use std::{
	collections::BTreeMap,
	sync::{Arc, Mutex},
	time::Duration,
};

type Result<T> = std::result::Result<T, crate::BoxError>;
type Active = Arc<Mutex<BTreeMap<String, Arc<Meter>>>>;
pub(crate) use api::attach;

fn now() -> i64 {
	chrono::Utc::now().timestamp_millis()
}

#[derive(serde::Deserialize, Clone)]
struct Task {
	server: String,
	id: String,
	#[serde(default)]
	revision: i64,
	#[serde(default)]
	run: Value,
	#[serde(default)]
	disabled: bool,
	kind: String,
	start_ms: Option<i64>,
}
impl Task {
	fn key(&self) -> String {
		format!("{}:{}", self.server, self.id)
	}
	async fn change(&self, p: &Remote, after: Value) -> Result<bool> {
		let op = Call::Run {
			id: self.id.clone(),
			revision: self.revision,
			before: self.run.clone(),
			after,
		};
		Ok(p.call(&op).await? == true)
	}
}
