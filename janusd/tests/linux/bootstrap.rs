// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated PostgreSQL login with CREATEDB"]
fn create_and_reopen() {
	let mut l = Lab::credentials();
	let name = l.dbname("one");
	let other = l.dbname("two");
	let owner = |l: &Lab, name: &str| {
		output(l.db_admin("postgres").args([
			"-c",
			&format!("SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname='{name}'"),
		]))
	};
	assert!(owner(&l, &name).is_empty() && owner(&l, &other).is_empty());
	let cfg = l
		.settings("one")
		.replace(&format!("catalog=\"{name}\""), &format!("catalog=\"{other}\""));
	l.write(server::CONFIG, cfg);
	// Also clean up if startup fails after creating the database.
	let first = std::panic::catch_unwind(|| l.start("one", server::CONFIG, port(), false));
	for name in [name, other] {
		if owner(&l, &name).as_slice() == b"janus_test_server\n" {
			l.db.push(name);
		}
	}
	let server = first.unwrap();
	assert_eq!(l.db.len(), 2);
	assert_eq!(
		l.sql_at(
			"two",
			"SELECT bool_and(relowner=current_user::regrole) FROM pg_class WHERE oid IN (
			'janus_browse.snapshot'::regclass,'catalog.repository'::regclass)"
		),
		"t"
	);
	assert_eq!(
		l.sql_at(
			"two",
			"SELECT proowner=current_user::regrole FROM pg_proc WHERE oid='catalog.erase_managed(text,bytea)'::regprocedure"
		),
		"t"
	);
	l.sql("INSERT INTO hive.preference VALUES ('test',1,'one','{}')");
	drop(server);
	let server = l.start("one", server::CONFIG, port(), false);
	assert_eq!(l.sql("SELECT revision FROM hive.preference WHERE device='test'"), "1");
	drop(server);
}
