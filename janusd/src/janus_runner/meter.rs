// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Mutex, Value, json};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

pub(super) struct Meter {
	pub bytes: AtomicU64,
	pub files: AtomicU64,
	pub total: AtomicU64,
	pub stop: AtomicBool,
	pub start: Instant,
	history: Mutex<(u64, u64, Vec<u64>)>,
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
		let mut h = self.history.lock().unwrap();
		let (last, n, chart) = &mut *h;
		let b = self.bytes.load(Relaxed);
		let ms = self.start.elapsed().as_millis().max(1) as u64;
		let elapsed = ms - *last;
		if elapsed >= 480 {
			chart.push((b - *n).saturating_mul(1000) / elapsed);
			if chart.len() > 32 {
				chart.remove(0);
			}
			*n = b;
			*last = ms;
		}
		let avg = b.saturating_mul(1000) / ms;
		let rate = chart.last().copied().unwrap_or(avg);
		json!({"bytes":b,"total":self.total.load(Relaxed),"files":self.files.load(Relaxed),"rate":rate,
 "average":avg,"chart":chart,"elapsed":ms,"stopping":self.stop.load(Relaxed)})
	}
	pub fn finish(&self) -> Value {
		let mut v = self.sample();
		let (last, n, chart) = &mut *self.history.lock().unwrap();
		let ms = self.start.elapsed().as_millis().max(1) as u64;
		let b = self.bytes.load(Relaxed);
		if b > *n && ms > *last {
			chart.push((b - *n).saturating_mul(1000) / (ms - *last))
		}
		v["chart"] = json!(chart);
		v["stopping"] = json!(false);
		v
	}
}
