// SPDX-License-Identifier: GPL-3.0-or-later
//! Use the real CLI and browser exchange. Keep credentials out of process arguments.
use super::*;
mod restart;
impl Node {
	pub(in super::super) fn curl(&self) -> Command {
		let mut cmd = Command::new("curl");
		cmd.arg("-q");
		if let Some(cookie) = &self.cookie {
			cmd.arg("--cookie")
				.arg(cookie.path())
				.args(["-H", &format!("Origin: http://{}", self.addr)]);
		}
		cmd
	}

	pub(super) fn authorize(&mut self, mut cli: Command) {
		let address = &self.addr;
		let status = output(self.curl().args([
			"-sS",
			"--noproxy",
			"*",
			"-m",
			"10",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			&format!("http://{address}/api/client"),
		]));
		assert_eq!(status, b"401");
		let code = output(cli.args(["--web-code", address.rsplit(':').next().unwrap()]));
		assert_eq!(code.len(), 33);
		let jar = tempfile::NamedTempFile::new().unwrap();
		let mut req = self
			.curl()
			.arg("--cookie-jar")
			.arg(jar.path())
			.args([
				"-sfS",
				"--noproxy",
				"*",
				"-m",
				"10",
				"-H",
				&format!("Origin: http://{address}"),
				"--data-binary",
				"@-",
				&format!("http://{address}/api/client/session"),
			])
			.stdin(Stdio::piped())
			.spawn()
			.unwrap();
		req.stdin.take().unwrap().write_all(&code).unwrap();
		assert!(req.wait().unwrap().success());
		self.cookie = Some(jar);
	}
}
