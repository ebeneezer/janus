// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A pending invitation must not expose the application router to anonymous TLS.
fn anonymous(l: &Lab, server: &Node) {
	let credentials: V = serde_json::from_str(&l.text(BUNDLE)).unwrap();
	l.write("root.pem", credentials["ca.pem"].as_str().unwrap());
	let response = l
		.cmd("curl")
		.args([
			"-q",
			"-s",
			"--noproxy",
			"*",
			"--max-time",
			"5",
			"--cacert",
			"root.pem",
			"-X",
			"POST",
			&format!("https://{}/api/hive/invite", server.addr),
		])
		.output()
		.unwrap();
	assert!(!response.status.success());
	assert!(response.stdout.is_empty());
}

#[test]
#[ignore = "isolated Linux installer, TLS and curl"]
fn two_devices_one_grant() {
	let l = lab();
	let (server, ticket) = launch(&l);
	anonymous(&l, &server);
	let clients = [client(&l, "a.toml"), client(&l, "b.toml")];
	let requests = clients.each_ref().map(|device| {
		let mut child = device
			.curl()
			.args([
				"-sS",
				"--noproxy",
				"*",
				"--max-time",
				"20",
				"-w",
				"%{http_code}",
				"-o",
				"/dev/null",
				"-H",
				"Content-Type: application/json",
				"--data-binary",
				"@-",
				&format!("https://{}/api/{JOIN}", device.addr),
			])
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.spawn()
			.unwrap();
		serde_json::to_writer(child.stdin.take().unwrap(), &ticket).unwrap();
		child
	});
	let mut statuses = requests.map(|p| p.wait_with_output().unwrap().stdout);
	statuses.sort();
	assert_eq!(statuses, [b"204", b"400"]);
	let cfg: toml::Table = toml::from_str(&l.text(SETTINGS)).unwrap();
	for key in ["clients", "members"] {
		assert_eq!(cfg[key].as_table().unwrap().len(), 1);
	}
}
