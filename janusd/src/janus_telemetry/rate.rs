// SPDX-License-Identifier: GPL-3.0-or-later
use serde_json::{Value, json};
use std::sync::Mutex;

#[derive(Default, Copy, Clone)]
struct Counts {
	tick: u64,
	files: u64,
	bytes: u64,
}
#[derive(Default)]
struct Window {
	total: Counts,
	seconds: [Counts; 5],
	used: bool,
}
#[derive(Default)]
pub(super) struct Rate(Mutex<Window>);

impl Rate {
	pub(super) fn add(&self, tick: u64, files: u64, bytes: u64) {
		let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
		w.used = true;
		w.total.files += files;
		w.total.bytes += bytes;
		let slot = &mut w.seconds[(tick % 5) as usize];
		if slot.tick > tick {
			return;
		}
		if slot.tick != tick {
			*slot = Counts { tick, files, bytes }
		} else {
			slot.files += files;
			slot.bytes += bytes;
		}
	}
	pub(super) fn snapshot(&self, now: u64) -> Value {
		let w = self.0.lock().unwrap_or_else(|e| e.into_inner());
		if !w.used {
			return Value::Null;
		}
		let mut files = 0;
		let mut bytes = 0;
		for s in w.seconds {
			if now.saturating_sub(s.tick) < 5 {
				files += s.files;
				bytes += s.bytes
			}
		}
		json!({"files":w.total.files,"bytes":w.total.bytes.to_string(),
   "files_per_second":files as f64/5.0,"mib_per_second":bytes as f64/(5.0*1048576.0)})
	}
}
#[test]
fn idle_and_expired() {
	let r = Rate::default();
	assert!(r.snapshot(0).is_null());
	r.add(1, 3, 1048576);
	r.add(2, 7, 4194304);
	assert_eq!(r.snapshot(5)["files_per_second"], 2.0);
	assert_eq!(r.snapshot(5)["mib_per_second"], 1.0);
	assert_eq!(r.snapshot(7)["mib_per_second"], 0.0);
	assert_eq!(r.snapshot(7)["files"], 10);
}
