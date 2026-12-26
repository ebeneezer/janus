// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "requires PostgreSQL, OpenSSL and curl"]
fn validation_and_stale_save() {
	let l = Lab::database();
	let original = l.local();
	l.write(server::CONFIG, &original);
	let pair = l.pair();
	let a = &pair.1;
	let call = |row: &V| a.expect("PUT", HOST, row, 200);
	let old = a.get(HOST);
	let original = l.config();
	assert!(old["host"].get("repositories").is_none());
	let mut row = a.get(HOST);
	row["host"]["loglevel"] = json!(9);
	assert!(call(&row).get("error").is_some());
	assert!(l.config() == original);
	row["host"]["loglevel"] = json!(2);
	row["host"]["indexer"]["interval_seconds"] = json!(23);
	let mut changed = call(&row);
	assert!(changed.get("error").is_none(), "{changed}");
	assert!(l.config().contains("[indexer]"));
	assert_eq!(changed["host"], row["host"]);
	assert_eq!(a.get(HOST), changed);
	assert!(call(&old).get("error").is_some());
	assert_eq!(a.get(HOST), changed);
	assert!(l.config().contains(&format!("sample=\"{}/repo\"", l.base())));
	fs::remove_file(l.p("one/database")).unwrap();
	changed["host"]["indexer"]["enabled"] = json!(true);
	assert!(call(&changed).get("error").is_some());
	assert_eq!(a.get(HOST)["host"]["indexer"]["enabled"], false);
}
#[test]
#[ignore = "requires PostgreSQL, OpenSSL and curl"]
fn database_switch() {
	let l = Lab::database();
	l.write(server::CONFIG, l.settings("one"));
	let pair = l.pair();
	let a = &pair.1;
	let mut row = a.get(HOST);
	let put = |v: &V| a.expect("PUT", HOST, v, 200);
	let original = l.config();
	row["host"]["database"]["state"] = json!(l.dbname("two"));
	row["host"]["database"]["host"] = json!("untrusted.invalid");
	assert!(put(&row)["error"].is_string());
	assert!(l.config() == original);
	row["host"]["database"]["host"] = json!(central::host());
	let after = put(&row);
	assert_eq!(after["host"], row["host"], "{after}");
	assert_eq!(a.get(HOST), after);
	assert!(l.config().contains(&l.dbname("two")));
}
