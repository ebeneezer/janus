// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "disposable PostgreSQL databases and client identities"]
fn first_setup() {
	let mut l = Lab::credentials();
	let (cat, state) = (l.dbname("one"), l.dbname("two"));
	let host = central::host();
	let conf = format!("name='one'\n[clients]\nalice='127.0.0.1'\n[database]\ntrusted_endpoints=['{host}:5432']\n");
	l.write(server::CONFIG, &conf);
	let pair = l.pair();
	let client = &pair.1;
	let mut setup = client.get(HOST);
	assert!(setup["host"]["database"]["backend"].is_null());
	let query = |l: &Lab| {
		String::from_utf8(output(l.db_admin("postgres").args([
			"-c",
			&format!(
				"SELECT datname FROM pg_database WHERE datname IN ('{cat}','{state}') AND datdba='janus_test_server'::regrole"
			),
		])))
		.unwrap()
	};
	assert!(query(&l).is_empty());
	setup["host"]["database"] =
		json!({"backend":"postgresql","host":host,"port":5432,"user":"janus_test_server","catalog":cat,"state":state});
	let result = std::panic::catch_unwind(|| client.expect("PUT", HOST, &setup, 200));
	l.db = query(&l).lines().map(str::to_owned).collect();
	let saved = result.unwrap();
	assert_eq!(saved["host"], setup["host"], "{saved}");
	assert_eq!(l.db.len(), 2);
	assert_eq!(client.get(HOST), saved);
	assert_eq!(client.get(DEF), json!([]));
}
