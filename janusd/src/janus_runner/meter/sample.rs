// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Meter, Value, json};

impl Meter {
	/// Add transient measurements to the running task only.
	pub fn sample(&self) -> Value {
		let mut v = self.snapshot(false);
		v["recent"] = self.recent.sample();
		if let Some(factor) = self.savings.factor() {
			v["compression"] = json!(factor);
		}
		v
	}
}

#[test]
fn compression_tracks_written_payload_only() {
	use crate::janus_catalog::backup::wire::Compression;
	use std::io::Write;
	for mode in [Compression::Lz4, Compression::Zstd] {
		let m = Meter::default();
		m.begin(101);
		let mut bytes = Vec::new();
		assert!(m.sample().get("compression").is_none());
		{
			let mut stream = mode.encode(&mut bytes, &m.savings).unwrap();
			stream.write_all(b"x").unwrap();
			assert_eq!(m.sample()["compression"], 1.0);
			stream.write_all(&[42; 100]).unwrap();
		}
		let stored = bytes.len() - 1 - 2 * 8;
		assert_eq!(m.sample()["compression"], 1.0 + (101 - stored) as f64 / 101.0);
		assert!(m.finish().get("compression").is_none());
		let empty = Meter::default();
		let mut short = [0; 3];
		assert!(
			mode
				.encode(&mut short[..], &empty.savings)
				.unwrap()
				.write_all(&[0; 100])
				.is_err()
		);
		assert!(empty.sample().get("compression").is_none());
	}
}
