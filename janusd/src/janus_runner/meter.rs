// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Mutex, Value, json, throughput::History};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;
pub(super) struct Meter {
	pub bytes: AtomicU64,
	pub files: AtomicU64,
	pub total: AtomicU64,
	pub stop: AtomicBool,
	pub start: Instant,
	history: Mutex<History>,
}
impl Default for Meter {
	fn default() -> Self {
		Self {
			bytes: 0.into(),
			files: 0.into(),
			total: 0.into(),
			stop: false.into(),
			start: Instant::now(),
			history: Mutex::default(),
		}
	}
}
impl Meter {
	pub fn check(&self) -> std::io::Result<()> {
		if self.stop.load(Relaxed) {
			return Err(std::io::Error::other("Stopped"));
		}
		Ok(())
	}
	pub fn sample(&self) -> Value {
		self.snapshot(false)
	}
	pub fn finish(&self) -> Value {
		self.snapshot(true)
	}
	fn snapshot(&self, finish: bool) -> Value {
		let mut h = self.history.lock().unwrap();
		let files = self.files.load(Relaxed);
		let bytes = self.bytes.load(Relaxed);
		let ms = self.start.elapsed().as_millis().max(1) as u64;
		let fps = h.update(ms, bytes, files, finish);
		let avg = bytes.saturating_mul(1000) / ms;
		let rate = if finish {
			avg
		} else {
			h.chart.last().copied().unwrap_or(avg)
		};
		json!({"bytes":bytes,"total":self.total.load(Relaxed),"files":files,"rate":rate,
 "files_per_second":fps,"average":avg,"chart":h.chart,"elapsed":ms,"stopping":!finish&&self.stop.load(Relaxed)})
	}
}
