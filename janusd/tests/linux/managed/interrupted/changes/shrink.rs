// SPDX-License-Identifier: GPL-3.0-or-later
//! Check a smaller, complete file on a repeating task.
use super::*;

#[test]
#[ignore = "Local Borg and disposable Janus pair"]
fn fewer_bytes_on_repeat() {
	let l = Lab::new();
	l.mkdir("src");
	let n = copy(&l, "Cargo.toml", "file");
	let path = l.p("src/file");
	let paths = json!([path]);
	let (l, server, a, mut task) = launch(l, paths, n);
	task["interval_minutes"] = json!(60);
	gate::hold(&l, &server, || {
		a.put(&format!("{}?activate=true", entry("a")), &task);
		let key = format!("one:{}", "a".repeat(32));
		until(10, || a.get(RUNS)[&key]["waiting_for_repo"] == true);
		fs::OpenOptions::new()
			.write(true)
			.open(&path)
			.unwrap()
			.set_len(n - 93)
			.unwrap();
	});
	until(30, || a.get(DEF)[0]["run"]["changes"]["count"] == 1);
	let run = &a.get(DEF)[0]["run"];
	assert_eq!(run["state"], "waiting");
	assert!(run["due"].as_i64().is_some_and(|t| t > 0));
	assert_eq!(run["bytes"], n - 93);
	assert_eq!(run["total"], n - 93);
	assert_eq!(
		run["changes"],
		json!({"planned":n,"count":1,"items":[{"path":path,"kind":"modified","before":n,"after":n-93}]})
	);
}
