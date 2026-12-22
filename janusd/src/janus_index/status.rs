// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Status(Arc<Mutex<Value>>);
impl Status {
	pub fn new(enabled: bool, seconds: u64) -> Self {
		Self(Arc::new(Mutex::new(
			json!({"enabled":enabled,"interval_seconds":seconds,"repositories":{}}),
		)))
	}
	pub fn interval(&self, n: u64) {
		self.0.lock().unwrap()["interval_seconds"] = json!(n);
	}
	pub fn snapshot(&self) -> Value {
		self.0.lock().unwrap().clone()
	}
	pub fn record(&self, name: &str, stage: &str, result: Option<Value>) {
		let mut s = self.0.lock().unwrap();
		let row = &mut s["repositories"][name];
		row["stage"] = json!(stage);
		if let Some(r) = result {
			row["checked_ms"] = json!(chrono::Utc::now().timestamp_millis());
			if r["changed"] == true {
				row["last_change"] = r.clone()
			}
			row["result"] = r;
		}
	}
}
