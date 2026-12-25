// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "Local Borg, isolated Janus pair, JANUS_TEST_BACKUP_PATHS"]
fn stop_and_remove() {
	let (l, server, a, task) = setup();
	let lock = l.p("new/sample/lock.exclusive");
	let locks = l.p("new/sample/locks");
	let held = || lock.exists() || (locks.is_dir() && fs::read_dir(&locks).unwrap().next().is_some());
	let generation_before = generation(&a);
	let status = || a.catalog("status")["indexer"]["repositories"]["sample"].take();
	let before = status()["checked_ms"].clone();
	let path = entry("a");
	a.put(&format!("{path}?activate=true"), &task);
	until(22, || {
		let row = &a.get(DEF)[0]["run"];
		assert_ne!(row["state"], "failed", "{row}");
		held()
			&& a.get(RUNS)[format!("one:{}", "a".repeat(32))]["bytes"]
				.as_u64()
				.unwrap_or_default()
				> 5_000_000
	});
	assert_eq!(a.post("client/hosts/one/check", &json!({}))["queued"], true);
	pause(350);
	assert!(held());
	assert_eq!(status()["stage"], "ready");
	let snapshot = restart::owner(&l);
	let row = &a.get(DEF)[0];
	a.expect("POST", "client/stop", row, 204);
	a.monitor(1, "stopped", 0);
	a.expect("DELETE", &path, &V::Null, 204);
	assert_eq!(a.get(DEF), json!([]));
	until(10, || !held());
	until(12, || {
		let s = status();
		s["stage"] == "ready" && s["checked_ms"] != before
	});
	assert_eq!(generation(&a), generation_before);
	drop((a, server));
	if let Some(owner) = snapshot {
		restart::check(&l, owner, &generation_before);
	}
}
