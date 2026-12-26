// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::io::{BufRead, BufReader};
pub(in super::super) fn prompt(n: &Node, data: &V, allow: bool) -> V {
	let mut child = n
		.curl()
		.args([
			"-sN",
			"--noproxy",
			"*",
			"-m",
			"12",
			&format!("https://{}/api/client/peers/events", n.addr),
		])
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	let lines = BufReader::new(child.stdout.take().unwrap()).lines();
	let mut choice = None;
	for line in lines {
		let line = line.unwrap();
		let Some(payload) = line.strip_prefix("data:") else {
			continue;
		};
		assert!(!payload.contains(data["token"].as_str().unwrap()));
		let snapshot = decode(payload.as_bytes());
		if let Some(p) = snapshot["browsers"]
			.as_array()
			.unwrap()
			.iter()
			.find(|p| p["code"] == data["code"])
		{
			assert_eq!(p["peer"], "127.0.0.1");
			assert_eq!(p["client"], "alice");
			choice = Some(json!({"id":p["id"],"allow":allow}));
			break;
		}
	}
	let _ = child.kill();
	child.wait().unwrap();
	choice.expect("missing prompt")
}
