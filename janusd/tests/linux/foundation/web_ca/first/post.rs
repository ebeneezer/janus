// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[track_caller]
pub(super) fn exchange(n: &mut Node, route: &str, origin: &str, token: &str, expected: u16) {
	let jar = tempfile::NamedTempFile::new().unwrap();
	let mut child = n
		.anonymous()
		.arg("--cookie-jar")
		.arg(jar.path())
		.args([
			"-sS",
			"--noproxy",
			"*",
			"-m",
			"10",
			"-H",
			&format!("Origin: {origin}"),
			"--data-binary",
			"@-",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			&format!("https://{}/api/client/{route}", n.addr),
		])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()
		.unwrap();
	child.stdin.take().unwrap().write_all(token.as_bytes()).unwrap();
	let out = child.wait_with_output().unwrap();
	assert!(out.status.success());
	assert_eq!(out.stdout, expected.to_string().as_bytes());
	let text = fs::read_to_string(jar.path()).unwrap();
	if expected == 204 {
		let port = n.addr.rsplit_once(':').unwrap().1;
		assert!(text.contains(&format!("\t__Secure-janus-{port}\t")));
		assert!(text.contains("#HttpOnly_127.0.0.1\tFALSE\t/api/\tTRUE\t"));
		assert!(!text.contains(token));
		n.cookie = Some(jar);
	} else {
		assert!(!text.contains("__Secure-janus-"));
	}
}
