// SPDX-License-Identifier: GPL-3.0-or-later
//! Counts use the same clock window as the byte chart on each run.
#[derive(Default)]
pub(super) struct History {
	ms: u64,
	bytes: u64,
	files: u64,
	fps: Option<f64>,
	pub chart: Vec<u64>,
}
impl History {
	pub fn update(&mut self, ms: u64, bytes: u64, files: u64, finish: bool) -> f64 {
		let elapsed = ms.saturating_sub(self.ms);
		if elapsed >= 480 || (finish && elapsed > 0 && bytes > self.bytes) {
			self.fps = Some((files - self.files) as f64 * 1000.0 / elapsed as f64);
			self.chart.push((bytes - self.bytes).saturating_mul(1000) / elapsed);
			if self.chart.len() > 32 {
				self.chart.remove(0);
			}
			self.ms = ms;
			self.bytes = bytes;
			self.files = files;
		}
		let avg = files as f64 * 1000.0 / ms.max(1) as f64;
		if finish { avg } else { self.fps.unwrap_or(avg) }
	}
}

#[test]
fn independent_windows() {
	let mut a = History::default();
	let mut b = History::default();
	assert_eq!(a.update(500, 1000, 4, false), 8.0);
	assert_eq!(b.update(500, 3000, 1, false), 2.0);
	assert_eq!(a.update(550, 1100, 5, false), 8.0);
	assert_eq!(a.update(1000, 1200, 5, false), 2.0);
	assert_eq!(a.update(1000, 1200, 5, true), 5.0);
	assert_eq!(a.chart, [2000, 400]);
	assert_eq!(b.chart, [6000]);
}
