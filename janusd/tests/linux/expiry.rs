// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and pre-upgrade trash"]
fn legacy_trash() {
	let l = managed::setup();
	let id = "a".repeat(64);
	l.mkdir(&format!("new/.trash/{id}"));
	l.write(&format!("new/.trash/{id}/config"), format!("id = {id}"));
	l.write("exports/old.key", format!("BORG_KEY {id}\n"));
	l.write(
		&format!("exports/trash-{id}"),
		format!("{} old\n", chrono::Utc::now().timestamp()),
	);
	let markers = fs::read_dir(l.p("exports"))
		.unwrap()
		.map(|e| e.unwrap().path())
		.filter(|p| p.file_name().unwrap().as_bytes().starts_with(b"trash-"))
		.collect::<Vec<_>>();
	assert_eq!(markers.len(), 1);
	let marker = &markers[0];
	let target = l
		.p("new/.trash")
		.join(&marker.file_name().unwrap().to_str().unwrap()[6..]);
	assert!(target.is_dir());
	let id = "b".repeat(64);
	let other = l.p("new/.trash").join(&id);
	fs::create_dir(&other).unwrap();
	fs::write(other.join("config"), format!("id = {id}")).unwrap();
	let restart = || {
		let mut n = l.start("one", server::CONFIG, port(), false);
		pause(3800);
		assert!(n.child.try_wait().unwrap().is_none());
	};
	restart();
	assert!(target.is_dir());
	let data = fs::read_to_string(marker).unwrap();
	fs::write(marker, format!("1 {}\n", data.split_whitespace().nth(1).unwrap())).unwrap();
	restart();
	assert!(!marker.exists() && !target.exists() && other.exists());
}
