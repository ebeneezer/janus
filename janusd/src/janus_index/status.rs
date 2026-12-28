// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Value, json};
use std::sync::{Arc, Mutex};

use tokio::time::Instant;
#[derive(Clone)]
pub struct Status(Arc<Mutex<Value>>, Arc<Mutex<Option<Instant>>>);
impl Status {
	pub fn new(enabled: bool, seconds: u64) -> Self {
		Self(
			Arc::new(Mutex::new(
				json!({"enabled":enabled,"interval_seconds":seconds,"repositories":{}}),
			)),
			Default::default(),
		)
	}
	pub fn due(&self, at: Instant) {
		*self.1.lock().unwrap() = Some(at);
	}
	pub fn interval(&self, n: u64) {
		self.0.lock().unwrap()["interval_seconds"] = json!(n);
	}
	pub fn snapshot(&self) -> Value {
		let mut v = self.0.lock().unwrap().clone();
		if let Some(at) = *self.1.lock().unwrap() {
			v["remaining_ms"] = json!(at.saturating_duration_since(Instant::now()).as_millis());
		}
		v
	}
	pub fn record(&self, name: &str, stage: &str, result: Option<Value>) {
		let mut s = self.0.lock().unwrap();
		let row = &mut s["repositories"][name];
		row["stage"] = json!(stage);
		if let Some(r) = result {
			row["checked_ms"] = json!(chrono::Utc::now().timestamp_millis());
			if r["changed"] == true {
				row["published_ms"] = row["checked_ms"].clone();
				row["last_change"] = r.clone()
			}
			row["result"] = r;
		}
	}
}
