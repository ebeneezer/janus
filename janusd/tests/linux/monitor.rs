// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Node {
	pub(super) fn arm(&self) {
		for row in self.get(DEF).as_array().unwrap() {
			if row.get("run").is_none() {
				self.run(row)
			}
		}
	}
	pub(super) fn monitor(&self, count: usize, status: &str, minimum: usize) {
		let mut parallel = 0;
		until(26, || {
			parallel = parallel.max(self.get(RUNS).as_object().unwrap().len());
			let rows = self.get(DEF);
			let tasks = rows.as_array().unwrap();
			if status == "complete" {
				assert!(!tasks.iter().any(|v| v["run"]["state"] == "failed"), "{rows}");
			}
			if tasks.iter().filter(|v| v["run"]["state"] == status).count() != count {
				return false;
			}
			assert!(parallel >= minimum, "{parallel} < {minimum}");
			if status == "complete" {
				for row in tasks {
					let r = &row["run"];
					assert_eq!(r["files"], 1);
					assert_eq!(r["bytes"], 16777216);
					assert_eq!(r["total"], 16777216);
					for key in ["average", "files_per_second"] {
						assert!(r[key].as_f64().unwrap() > 0.0);
					}
				}
			}
			true
		});
	}
	pub(super) fn completed(&self, id: &str) -> V {
		let mut run = V::Null;
		until(25, || {
			let rows = self.get(DEF);
			let row = rows
				.as_array()
				.unwrap()
				.iter()
				.find(|v| v["id"] == id.repeat(32))
				.unwrap();
			run = row["run"].clone();
			!matches!(run["state"].as_str(), Some("waiting" | "running"))
		});
		assert_eq!(run["state"], "complete", "{run}");
		run
	}
}
