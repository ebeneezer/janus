// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn repository_wait_has_no_samples_or_transfer_time() {
	let m = Meter::default();
	m.waiting_for_repo.store(true, Relaxed);
	for _ in 0..3 {
		let queued = m.sample();
		assert_eq!(queued["waiting_for_repo"], true);
		assert_eq!(queued["elapsed"], 0);
		assert!(queued["average"].is_null() && queued["chart"].is_null());
	}
	m.waiting_for_repo.store(false, Relaxed);
	let start = m.begin(4_000_000);
	assert_eq!(m.transfer.lock().unwrap().as_ref().unwrap().0, start);
	assert_eq!(m.sample()["chart"], json!([]));
	m.bytes.store(2_000_000, Relaxed);
	m.files.store(1, Relaxed);
	let result = m.finish();
	let elapsed = result["elapsed"].as_u64().unwrap();
	assert_eq!(result["average"], 2_000_000_000 / elapsed);
	assert_eq!(result["files_per_second"], 1000.0 / elapsed as f64);
	assert_eq!(result["total"], 4_000_000);
}

#[test]
fn live_names_are_local_to_each_run() {
	let m = Meter::default();
	m.begin(4);
	m.recent.note(std::path::Path::new("source/folder/a"));
	assert_eq!(m.sample()["recent"], json!([[1, "a"]]));
	assert!(m.finish().get("recent").is_none());
	assert_eq!(Meter::default().sample()["recent"], json!([]));
}
