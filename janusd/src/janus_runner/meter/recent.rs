// SPDX-License-Identifier: GPL-3.0-or-later
//! Sample names locally. Never include them in the stored run result.
use super::{Mutex, Value, json};
use std::{
	collections::VecDeque,
	path::Path,
	time::{Duration, Instant},
};

#[derive(Default)]
pub(crate) struct Recent(Mutex<Window>);

#[derive(Default)]
struct Window {
	last: Option<Instant>,
	pending: Vec<u8>,
	names: VecDeque<(u64, String)>,
}
impl Window {
	fn flush(&mut self, now: Instant) {
		if self.pending.is_empty()
			|| self
				.last
				.is_some_and(|t| now.duration_since(t) < Duration::from_millis(250))
		{
			return;
		}
		self.last = Some(now);
		let id = self.names.back().map_or(1, |(id, _)| id + 1);
		if self.names.len() == 4 {
			self.names.pop_front();
		}
		self
			.names
			.push_back((id, String::from_utf8_lossy(&self.pending).into_owned()));
		self.pending.clear();
	}
}

impl Recent {
	pub fn note(&self, path: &Path) {
		if let Some(name) = path.file_name() {
			let mut w = self.0.lock().unwrap();
			w.pending.clear();
			w.pending.extend_from_slice(name.as_encoded_bytes());
			w.flush(Instant::now());
		}
	}

	pub(super) fn sample(&self) -> Value {
		let mut w = self.0.lock().unwrap();
		w.flush(Instant::now());
		json!(w.names)
	}
}

#[test]
fn bursts_keep_the_last_name_and_only_four_rows() {
	let mut w = Window::default();
	let start = Instant::now();
	for i in 0..6 {
		let t = start + Duration::from_millis(i * 250);
		w.pending = vec![b'a' + i as u8];
		w.flush(t);
		w.pending = b"burst".to_vec();
		w.flush(t + Duration::from_millis(100));
	}
	assert_eq!(w.names.len(), 4);
	assert_eq!(w.names[0].1, "c");
	assert_eq!(w.names[3].1, "f");
	w.flush(start + Duration::from_millis(1500));
	assert_eq!(w.names[3].1, "burst");
}
