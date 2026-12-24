// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(l: &Lab, a: &Node, save: impl Fn(&str)) {
	let task = |name: &str| {
		a.get(DEF)
			.as_array()
			.unwrap()
			.iter()
			.find(|v| v["id"] == name.repeat(32))
			.unwrap()
			.clone()
	};
	save("d");
	let row = task("d");
	a.run(&row);
	a.expect("POST", RUNS, &row, 409);
	let key = format!("one:{}", "d".repeat(32));
	until(7, || a.get(RUNS).get(&key).is_some());
	a.expect("POST", "client/stop", &row, 204);
	a.monitor(1, "stopped", 0);
	assert!(!l.p("d/probe").exists());
	l.mkdir("e");
	l.write("e/probe", "previous");
	save("e");
	a.arm();
	until(17, || {
		let r = &task("e")["run"];
		if r["state"] != "waiting" || r["files"].as_u64().unwrap_or(0) == 0 {
			return false;
		}
		assert!(r["due"].as_u64().unwrap() > UNIX_EPOCH.elapsed().unwrap().as_millis() as u64 + 30000);
		assert!(fs::read(l.p("e/probe")).unwrap() == fs::read(l.p("probe")).unwrap());
		true
	});
}
