// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "temporary Borg executables, mTLS and PostgreSQL"]
fn local_borg_controls_series() {
	let l = Lab::database();
	l.write(server::CONFIG, format!("borg_version=\"2\"\n{}", l.local()));
	let install = |line: &str| {
		l.write(
			"stub.rs",
			format!(
				"fn main(){{if std::path::Path::new(\"broken\").exists(){{std::process::exit(1)}}println!({line:?});}}"
			),
		);
		output(
			Command::new("rustc")
				.current_dir(l.base())
				.args(["stub.rs", "-o", "next"]),
		);
		fs::rename(l.p("next"), l.p("borg")).unwrap();
	};
	install("borg 1.4.0");
	let addr = port();
	let mut server = Node {
		cookie: None,
		ca: None,
		addr: addr.clone(),
		child: l
			.daemon("one", server::CONFIG)
			.env("PATH", l.base())
			.args(["--bind", &addr])
			.spawn()
			.unwrap(),
	};
	until(8, || std::net::TcpStream::connect(&addr).is_ok());
	let client = l.client("alice", "one", &addr);
	let other = l.client("bob", "one", &addr);
	let mut settings = client.get(HOST);
	assert_eq!(settings["host"]["borg_version"], "1");
	settings["host"]["borg_version"] = json!("2");
	let saved = client.expect("PUT", HOST, &settings, 200);
	assert_eq!(saved["host"]["borg_version"], "1");
	assert!(!l.config().contains("borg_version"));
	let detected = |s: V| {
		until(24, || {
			[&client, &other]
				.iter()
				.all(|n| n.get("client/peers/series").get("one") == Some(&s))
		})
	};
	detected(json!("1"));
	install("borg 2.0.0b25");
	detected(json!("2"));
	assert_eq!(client.get(HOST)["host"]["borg_version"], "2");
	assert_eq!(client.catalog("status")["borg_version"], "borg 2.0.0b25");
	install("borg 3.0.0");
	detected(V::Null);
	install("borg 1.4.5");
	detected(json!("1"));
	l.write("broken", "");
	detected(V::Null);
	fs::remove_file(l.p("broken")).unwrap();
	detected(json!("1"));
	fs::remove_file(l.p("borg")).unwrap();
	detected(V::Null);
	assert!(server.child.try_wait().unwrap().is_none());
}
