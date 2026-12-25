// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "requires disposable MariaDB and MySQL sockets"]
fn switch_and_reconnect() {
	let l = Lab::new();
	l.identities();
	let socket = |key| std::env::var(key).unwrap();
	let maria = socket("JANUS_TEST_MARIA_SOCKET");
	let mysql = socket("JANUS_TEST_MYSQL_SOCKET");
	assert!(maria.starts_with('/') && mysql.starts_with('/'));
	let dir = PathBuf::from(socket("CREDENTIALS_DIRECTORY"));
	l.write("one/database", fs::read(dir.join("database")).unwrap());
	l.write(
		server::CONFIG,
		format!(
			"name='one'\n[clients]\nalice='127.0.0.1'\n[database]\ntrusted_endpoints=['{maria}:3306','{mysql}:3306']\n"
		),
	);
	let id = l
		.root
		.path()
		.file_name()
		.unwrap()
		.to_str()
		.unwrap()
		.trim_start_matches('.')
		.to_ascii_lowercase();
	let settings = |backend: &str, host: &str| {
		json!({
		"backend":backend,"host":host,"port":3306,"user":"janus_lab",
		"catalog":format!("jtest{id}cat"),"state":format!("jtest{id}state")
		})
	};
	let a = settings("mariadb", &maria);
	let b = settings("mysql", &mysql);
	{
		let (_server, client) = l.pair();
		for db in [&a, &b, &a, &b] {
			let mut form = client.get(HOST);
			form["host"]["database"] = db.clone();
			let saved = client.expect("PUT", HOST, &form, 200);
			assert_eq!(saved["host"], form["host"], "{saved}");
			assert_eq!(client.get(DEF), json!([]));
		}
		let mut bad = client.get(HOST);
		bad["host"]["database"] = settings("mysql", &maria);
		assert!(client.expect("PUT", HOST, &bad, 200)["error"].is_string());
	}
	let (_server, client) = l.pair();
	assert_eq!(client.get(HOST)["host"]["database"], b);
	assert_eq!(client.get(DEF), json!([]));
}
