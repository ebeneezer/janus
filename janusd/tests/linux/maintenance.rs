// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(l: &Lab, a: &Node, name: &str) {
	let path = "client/hosts/one/maintenance";
	let mut cfg = a.get(HOST);
	let p = &mut cfg["host"]["backup"];
	assert_eq!(p["prune_days"], 10);
	assert_eq!(p["prune_interval_days"], 0);
	p["prune_interval_days"] = json!(1);
	p["compact_days"] = json!(7);
	let saved = a.expect("PUT", HOST, &cfg, 200);
	assert_eq!(saved["host"]["backup"], cfg["host"]["backup"]);
	let read = || a.get(path);
	until(5, || {
		read()["compact"]["next"].is_number() && read()["prune"]["next"].is_number()
	});
	let due = read();
	let delta = due["compact"]["next"].as_i64().unwrap() - due["prune"]["next"].as_i64().unwrap();
	assert!((delta - 6 * 86400).abs() < 4);
	a.expect("POST", path, &json!({"revision":"wrong","confirm":true}), 502);
	let post = json!({"revision":saved["revision"],"confirm":true});
	assert_eq!(a.post(path, &post)["queued"], true);
	until(30, || read()["compact"]["report"]["time"].is_number());
	let now = read();
	let report = &now["compact"]["report"]["repositories"];
	assert_eq!(report[name]["status"], "Completed");
	assert_eq!(report["sample"]["status"], "Completed");
	assert!(report["sample"]["freed"].is_number());
	assert_eq!(now["compact"]["next"], due["compact"]["next"]);
	assert!(now["prune"]["report"].is_null());
	assert_eq!(l.sql("SELECT count(*) FROM hive.maintenance"), "2");
}
