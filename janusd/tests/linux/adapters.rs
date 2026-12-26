// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod upgrade;

#[test]
#[ignore = "loopback client and server with disposable identities"]
fn dialog_and_restart() {
	let l = configured();
	let path = l.p("catalog.sqlite3");
	let file = path.to_str().unwrap();
	let socket = l.p("missing.sock");
	let host = socket.to_str().unwrap();
	let db = json!({"backend":"sqlite","host":"","port":0,"user":"","catalog":file,"state":""});

	let (_server, client) = l.pair();
	assert_eq!(client.get(HOST)["host"]["database"], db);
	assert_eq!(client.get(DEF), json!([]));
	let current = client.get(HOST);
	let mut form = current.clone();
	form["host"]["database"] =
		json!({"backend":"mariadb","host":host,"port":3306,"user":"offline","catalog":"catalog1","state":"state1"});
	let result = client.expect("PUT", HOST, &form, 200);
	assert!(
		result["error"].as_str().is_some_and(|e| e.contains("database access")),
		"{result}"
	);
	assert_eq!(client.get(HOST), current);
	assert_eq!(client.get(DEF), json!([]));
	schedules::check(&client);
}

pub(super) fn configured() -> Lab {
	let l = Lab::new();
	l.identities();
	let path = l.p("catalog.sqlite3");
	let file = path.to_str().unwrap();
	let socket = l.p("missing.sock");
	let host = socket.to_str().unwrap();
	use std::os::unix::fs::PermissionsExt;
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	l.write(
		server::CONFIG,
		format!(
			"name='one'\n[clients]\nalice='127.0.0.1'\n[database]\ntrusted_endpoints=['sqlite:{file}','{host}:3306']\n"
		),
	);
	let db = json!({"backend":"sqlite","host":"","port":0,"user":"","catalog":file,"state":""});
	{
		let (_server, client) = l.pair();
		let mut form = client.get(HOST);
		form["host"]["database"] = db.clone();
		let saved = client.expect("PUT", HOST, &form, 200);
		assert_eq!(saved["host"], form["host"], "{saved}");
		assert_eq!(client.get(DEF), json!([]));
	}
	assert!(path.is_file());
	l
}
