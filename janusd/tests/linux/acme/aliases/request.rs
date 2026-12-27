// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn status(n: &Node, name: &str, host: &str, token: Option<&str>) -> u16 {
	let port = n.addr.split_once(':').unwrap().1;
	let mut cmd = n.anonymous();
	cmd.args([
		"-s",
		"--noproxy",
		"*",
		"-m",
		"5",
		"--resolve",
		&format!("{name}:{port}:127.0.0.1"),
		"-H",
		&format!("Host: {host}:{port}"),
		"-o",
		"/dev/null",
		"-w",
		"%{http_code}",
	]);
	let mut url = format!("https://{name}:{port}/");
	if token.is_some() {
		url.push_str("api/client/first");
		cmd.args(["-H", &format!("Origin: https://{host}:{port}"), "--data-binary", "@-"]);
	}
	let mut child = cmd
		.arg(url)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	if let Some(secret) = token {
		child.stdin.take().unwrap().write_all(secret.as_bytes()).unwrap();
	}
	let out = child.wait_with_output().unwrap();
	if !out.status.success() {
		assert_eq!(out.status.code(), Some(60));
	}
	String::from_utf8(out.stdout).unwrap().parse().unwrap()
}
