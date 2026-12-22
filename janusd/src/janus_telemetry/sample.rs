// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use serde_json::{Value, json};

/// Per-stage or per-device aggregate for this process.
#[derive(Default, Debug)]
pub struct Sample {
	calls: AtomicU64,
	errors: AtomicU64,
	bytes: AtomicU64,
	items: AtomicU64,
	micros: AtomicU64,
	max: AtomicU64,
}

impl Sample {
	/// Record a completed operation.
	pub fn add(&self, elapsed: Duration, items: u64, bytes: u64, failed: bool) {
		let us = elapsed.as_micros() as u64;
		self.micros.fetch_add(us, Relaxed);
		self.max.fetch_max(us, Relaxed);
		if failed {
			self.errors.fetch_add(1, Relaxed);
		}
		if items > 0 {
			self.items.fetch_add(items, Relaxed);
		}
		if bytes > 0 {
			self.bytes.fetch_add(bytes, Relaxed);
		}
		self.calls.fetch_add(1, Relaxed);
	}

	/// Return counters as decimal strings, or null before first use.
	pub fn snapshot(&self) -> Value {
		let calls = self.calls.load(Relaxed);
		if calls == 0 {
			return Value::Null;
		}
		json!({
			"calls": calls.to_string(),
			"errors": self.errors.load(Relaxed).to_string(),
			"items": self.items.load(Relaxed).to_string(),
			"bytes": self.bytes.load(Relaxed).to_string(),
			"total_us": self.micros.load(Relaxed).to_string(),
			"max_us": self.max.load(Relaxed).to_string()
		})
	}
}
