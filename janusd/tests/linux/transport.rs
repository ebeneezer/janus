// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Node {
	pub(super) fn bytes(&self, method: &str, path: &str, data: Option<&V>, status: u16) -> Vec<u8> {
		let mut c = self.curl();
		c.args([
			"-sS",
			"--noproxy",
			"*",
			"--max-time",
			"50",
			"-w",
			"%{http_code}",
			"-X",
			method,
			&format!("{}://{}/{path}", self.scheme(), self.addr),
		]);
		if data.is_some() {
			c.args(["-H", "Content-Type: application/json", "--data-binary", "@-"])
				.stdin(Stdio::piped());
		}
		let mut child = c.stdout(Stdio::piped()).spawn().unwrap();
		if let Some(v) = data {
			serde_json::to_writer(child.stdin.take().unwrap(), v).unwrap();
		}
		let r = child.wait_with_output().unwrap();
		assert!(r.status.success(), "{path}");
		let mut body = r.stdout;
		let code = body.split_off(body.len() - 3);
		assert_eq!(
			code,
			status.to_string().as_bytes(),
			"{method} {path}: {}",
			String::from_utf8_lossy(&body)
		);
		body
	}
	pub(super) fn expect(&self, m: &str, path: &str, v: &V, status: u16) -> V {
		let body = self.bytes(m, &format!("api/{path}"), Some(v), status);
		if path == "client/join" && status == 204 {
			self.hive_ca();
		}
		if status >= 400 { V::Null } else { decode(&body) }
	}
	pub(super) fn get(&self, path: &str) -> V {
		decode(&self.bytes("GET", &format!("api/{path}"), None, 200))
	}
	pub(super) fn put(&self, path: &str, v: &V) {
		self.expect("PUT", path, v, 204);
	}
	pub(super) fn post(&self, path: &str, v: &V) -> V {
		self.expect("POST", path, v, 200)
	}
	pub(super) fn catalog(&self, view: &str) -> V {
		self.post("catalog/read", &json!({"server":"one","view":view}))
	}
	pub(super) fn run(&self, row: &V) {
		self.expect("POST", RUNS, row, 204);
	}
}
