// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tempfile::NamedTempFile as Jar;
pub(super) fn call(n: &Node, jar: &Jar, path: &str, body: &str) -> (u16, V) {
	let url = format!("http://{}/api/client/browser/{path}", n.addr);
	let mut c = Command::new("curl")
		.args([
			"-q",
			"-sS",
			"--noproxy",
			"*",
			"-m",
			"10",
			"-w",
			"%{http_code}",
			"-H",
			&format!("Origin: http://{}", n.addr),
			"--data-binary",
			"@-",
			&url,
		])
		.arg("-c")
		.arg(jar.path())
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	c.stdin.take().unwrap().write_all(body.as_bytes()).unwrap();
	let out = c.wait_with_output().unwrap();
	assert!(out.status.success());
	let (body, code) = out.stdout.split_at(out.stdout.len() - 3);
	let status = std::str::from_utf8(code).unwrap().parse().unwrap();
	(status, if status == 200 { decode(body) } else { V::Null })
}
pub(super) fn verify(n: &Node, jar: &Jar, token: &str, allow: bool) {
	until(10, || match call(n, jar, "result", token).0 {
		202 => false,
		s => {
			assert_eq!(s, if allow { 204 } else { 410 });
			true
		}
	});
	let s = output(
		Command::new("curl")
			.args([
				"-q",
				"-sS",
				"--noproxy",
				"*",
				"-m",
				"10",
				"-o",
				"/dev/null",
				"-w",
				"%{http_code}",
				"-b",
			])
			.arg(jar.path())
			.arg(format!("http://{}/api/client", n.addr)),
	);
	assert_eq!(s, if allow { b"200" } else { b"401" });
	assert_eq!(call(n, jar, "result", token).0, 410);
}
mod event;
pub(super) use event::prompt;
