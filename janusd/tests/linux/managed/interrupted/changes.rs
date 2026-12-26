// SPDX-License-Identifier: GPL-3.0-or-later
//! Change only local copies of existing sources between planning and transfer.
use super::*;
mod gate;
mod shrink;
mod verify;

fn copy(l: &Lab, path: &str, name: &str) -> u64 {
	fs::copy(Path::new(ROOT).join(path), l.p("src").join(name)).unwrap()
}

#[test]
#[ignore = "Local Borg and disposable Janus pair"]
fn source_changes() {
	let l = Lab::new();
	l.mkdir("src");
	let same = copy(&l, "src/main.rs", "same");
	let kept = copy(&l, "src/lib.rs", "kept");
	let moved = copy(&l, "rustfmt.toml", "old");
	let before = copy(&l, "Cargo.toml", "changed");
	let planned = same + kept + moved + before;
	let paths = json!([l.p("src")]);
	let (l, server, a, task) = launch(l, paths, planned);
	let after = gate::hold(&l, &server, || {
		a.put(&format!("{}?activate=true", entry("a")), &task);
		let key = format!("one:{}", "a".repeat(32));
		until(10, || a.get(RUNS)[&key]["waiting_for_repo"] == true);
		fs::rename(l.p("src/old"), l.p("src/new")).unwrap();
		fs::File::open(l.p("src/same"))
			.unwrap()
			.set_modified(UNIX_EPOCH)
			.unwrap();
		copy(&l, "Cargo.lock", "changed")
	});
	let run = a.completed("a");
	let bytes = same + kept + moved + after;
	assert_eq!(run["bytes"], bytes);
	assert_eq!(run["total"], bytes);
	assert_eq!(run["files"], 4);
	assert_eq!(run["changes"]["planned"], planned);
	verify::items(&l, &run["changes"], moved, same, before, after);
	verify::restore(&l, &a, bytes);
	drop((a, server));
	for _ in 0..2 {
		let pair = l.pair();
		assert_eq!(pair.1.completed("a"), run);
	}
	let pair = l.pair();
	let a = &pair.1;
	let row = &a.get(DEF)[0];
	assert_eq!(row["id"], "a".repeat(32));
	a.run(row);
	let clean = a.completed("a");
	assert_eq!(clean["bytes"], bytes);
	assert_eq!(clean["total"], bytes);
	assert!(clean["changes"].is_null(), "{clean}");
}
