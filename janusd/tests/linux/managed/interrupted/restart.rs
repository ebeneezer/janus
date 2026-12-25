// SPDX-License-Identifier: GPL-3.0-or-later
//! Replay the observed Borg 1 owner in this lab only, after both daemons exited.
use super::*;
const LOCK: &str = "new/sample/lock.exclusive";
const ROSTER: &str = "new/sample/lock.roster";

pub(super) fn owner(l: &Lab) -> Option<(String, String)> {
	let path = l.p(LOCK);
	if !path.exists() {
		return None;
	}
	let name = fs::read_dir(path).unwrap().next().unwrap().unwrap().file_name();
	Some((name.into_string().unwrap(), l.text(ROSTER)))
}
pub(super) fn check(l: &Lab, (name, roster): (String, String), before: &V) {
	let mut body: V = serde_json::from_str(&roster).unwrap();
	let pid = body["exclusive"][0][1].as_u64().unwrap();
	let live = std::process::id();
	body["exclusive"][0][1] = json!(live);
	l.mkdir(LOCK);
	let original = format!("{LOCK}/{name}");
	let active = original.replace(&format!(".{pid}-"), &format!(".{live}-"));
	assert_ne!(active, original);
	l.write(&active, "");
	l.write(ROSTER, body.to_string());
	let state = |a: &Node| a.catalog("status")["indexer"]["repositories"]["sample"].take();
	{
		let (_server, a) = l.pair();
		until(15, || state(&a)["result"]["reason"] == "borg_busy");
		assert!(l.p(&active).exists());
		assert_eq!(generation(&a), *before);
	}
	fs::rename(l.p(&active), l.p(&original)).unwrap();
	l.write(ROSTER, roster);
	for _ in 0..2 {
		let (_server, a) = l.pair();
		until(15, || state(&a)["stage"] == "ready");
		assert!(!l.p(LOCK).exists());
		assert_eq!(generation(&a), *before);
	}
}
