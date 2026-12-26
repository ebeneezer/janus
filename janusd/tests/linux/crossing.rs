// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::io::{BufRead, BufReader};
pub(super) fn check(l: &Lab, a: &Node) {
	let mut lock = l
		.psql()
		.args(["-f", "-"])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	let mut tx = lock.stdin.take().unwrap();
	let mut rx = BufReader::new(lock.stdout.take().unwrap());
	writeln!(tx, "BEGIN;LOCK janus_browse.path_state;SELECT 'locked';").unwrap();
	let mut row = String::new();
	rx.read_line(&mut row).unwrap();
	assert_eq!(row.trim(), "locked");
	a.arm();
	until(15, || {
		l.sql("SELECT count(*) FROM pg_stat_activity WHERE datname=current_database() AND application_name='janusd-reader' AND wait_event_type='Lock'")
			== "2"
	});
	let mut cfg = l.config().parse::<toml_edit::DocumentMut>().unwrap();
	cfg["repositories"]["extra"] = toml_edit::value(format!("{}/repo", l.base()));
	l.replace(server::CONFIG, cfg.to_string());
	until(7, || {
		a.catalog("repositories")["repositories"]
			.as_array()
			.unwrap()
			.contains(&json!("extra"))
	});
	assert_eq!(a.get(RUNS).as_object().unwrap().len(), 2);
	writeln!(tx, "ROLLBACK;").unwrap();
	drop(tx);
	assert!(lock.wait().unwrap().success());
}
