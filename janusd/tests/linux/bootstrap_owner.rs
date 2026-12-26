// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "two disposable PostgreSQL logins"]
fn foreign_state_blocks_both_databases() {
	let mut l = Lab::credentials();
	let catalog = l.dbname("one");
	let state = l.dbname("two");
	output(
		l.db_admin("postgres")
			.args(["-c", &format!("CREATE DATABASE {state} TEMPLATE template0")]),
	);
	l.db.push(state.clone());
	let host = central::host();
	let original = format!("name='one'\n[clients]\nalice='127.0.0.1'\n[database]\ntrusted_endpoints=['{host}:5432']\n");
	l.write(server::CONFIG, &original);
	let pair = l.pair();
	let snapshot = l.config();
	let mut form = pair.1.get(HOST);
	form["host"]["database"] = json!({"backend":"postgresql","host":host,"port":5432,"user":"janus_test_server","catalog":catalog,"state":state});
	let result = pair.1.expect("PUT", HOST, &form, 200);
	let rows = output(l.db_admin("postgres").args([
		"-c",
		&format!("SELECT datname,pg_get_userbyid(datdba) FROM pg_database WHERE datname IN ('{state}','{catalog}')"),
	]));
	assert_eq!(String::from_utf8(rows).unwrap(), format!("{state}|janus_test_owner\n"));
	assert!(result["error"].is_string());
	assert!(l.config() == snapshot);
}
