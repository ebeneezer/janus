// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn send(n: &mut Node, origin: &str, token: &str) -> u16 {
	let jar = tempfile::NamedTempFile::new().unwrap();
	let mut cmd = n.anonymous();
	cmd.arg("--cookie-jar").arg(jar.path()).args([
		"-sS",
		"--noproxy",
		"*",
		"--max-time",
		"20",
		"-H",
		&format!("Origin: {origin}"),
		"--data-binary",
		"@-",
		"-o",
		"/dev/null",
		"-w",
		"%{http_code}",
		&format!("https://{}/api/client/setup", n.addr),
	]);
	let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
	child.stdin.take().unwrap().write_all(token.as_bytes()).unwrap();
	let output = child.wait_with_output().unwrap();
	assert!(output.status.success());
	let code = std::str::from_utf8(&output.stdout).unwrap().parse().unwrap();
	if code == 204 {
		let text = fs::read_to_string(jar.path()).unwrap();
		assert!(text.contains("__Secure-janus-") && text.contains("#HttpOnly_"));
		n.cookie = Some(jar);
	}
	code
}
