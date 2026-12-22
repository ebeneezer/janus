// SPDX-License-Identifier: GPL-3.0-or-later
use super::Telemetry;
use serde_json::{Value, json};

/// Logical flow, independent of whether this process sends or receives.
#[derive(Clone, Copy)]
pub enum Flow {
	/// Plain file payload toward a Borg host.
	Backup,
	/// Plain file payload toward a restore destination.
	Restore,
	/// File entries and serialized response bytes from the catalog.
	Catalog,
}

impl Telemetry {
	/// Report completed files and actual payload bytes, once per batch.
	/// Record at one boundary per process to avoid double counting.
	pub fn transfer(&self, flow: Flow, files: u64, bytes: u64) {
		self.rates[flow as usize].add(self.started.elapsed().as_secs(), files, bytes);
	}
	/// Totals since startup with rates averaged over five one-second buckets.
	pub fn transfers(&self) -> Value {
		let t = self.started.elapsed().as_secs();
		json!({"backup":self.rates[0].snapshot(t),"restore":self.rates[1].snapshot(t),"catalog":self.rates[2].snapshot(t)})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn both_profiles() {
		for client in [true, false] {
			let t = Telemetry::new(client);
			t.transfer(Flow::Backup, 4, 128);
			t.transfer(Flow::Restore, 6, 512);
			assert_eq!(t.transfers()["backup"]["files"], 4);
			assert_eq!(t.transfers()["restore"]["bytes"], "512");
			assert!(t.transfers()["catalog"].is_null());
		}
	}
}
