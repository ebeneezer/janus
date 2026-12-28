// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "private PostgreSQL and pre-upgrade trash"]
fn legacy_trash() {
	let l = managed::setup();
	l.mkdir("new/.trash");
	l.borg(&["init", "--encryption=repokey-blake2", "./new/old"]);
	let id = l.pin("new/old");
	let target = l.p("new/.trash").join(&id);
	fs::rename(l.p("new/old"), &target).unwrap();
	l.write("exports/old.key", format!("BORG_KEY {id}\n"));
	let marker = l.p("exports").join(format!("trash-{id}"));
	fs::write(&marker, format!("{} old\n", chrono::Utc::now().timestamp())).unwrap();

	// Even an expired receipt, matching key header and config cannot authorize
	// recursive removal of a directory that Borg does not recognize.
	let other_id = "b".repeat(64);
	let other = l.p("new/.trash").join(&other_id);
	fs::create_dir(&other).unwrap();
	fs::create_dir(other.join("data")).unwrap();
	fs::write(other.join("config"), format!("id = {other_id}")).unwrap();
	l.write("exports/other.key", format!("BORG_KEY {other_id}\n"));
	let receipt = l.p("exports").join(format!("trash-{other_id}"));
	fs::write(&receipt, "1 other\n").unwrap();

	let restart = || {
		let mut n = l.start("one", server::CONFIG, port(), false);
		pause(3800);
		assert!(n.child.try_wait().unwrap().is_none());
	};
	restart();
	assert!(target.is_dir());
	fs::write(&marker, "1 old\n").unwrap();
	restart();
	assert!(!marker.exists() && !target.exists());
	assert!(other.is_dir() && receipt.is_file());
}
