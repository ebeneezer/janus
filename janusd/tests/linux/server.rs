// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) const CONFIG: &str = "one/server.toml";
impl Lab {
	pub(super) fn database_settings(&self, who: &str) -> String {
		let host = central::host();
		let name = self.dbname(who);
		format!(
			r#"[database]
backend="postgresql"
host="{host}"
user="janus_test_server"
catalog="{name}"
state="{name}"
"#
		)
	}
	pub(super) fn settings(&self, who: &str) -> String {
		format!(
			r#"name="{who}"
[clients]
alice="127.0.0.1"
bob="127.0.0.1"
{}"#,
			self.database_settings(who)
		)
	}
	pub(super) fn local(&self) -> String {
		format!(
			"{}[repositories]\nsample=\"{}/repo\"\n",
			self.settings("one"),
			self.base()
		)
	}
	pub(super) fn config(&self) -> String {
		self.text(CONFIG)
	}
	pub(super) fn pin(&self, repo: &str) -> String {
		self
			.text(&format!("{repo}/config"))
			.lines()
			.find_map(|s| s.strip_prefix("id = "))
			.unwrap()
			.to_owned()
	}
	pub(super) fn admin(&self, op: &str) {
		output(self.daemon("one", CONFIG).arg(op));
	}
}

#[test]
#[ignore = "isolated SQLite server and authenticated loopback client"]
fn retire_release_route() {
	let l = adapters::configured();
	l.write(CONFIG, format!("{}\n[storage]\nrelease_dir='/unused'\n", l.config()));
	let (s, client) = l.pair();
	for method in ["HEAD", "GET", "PUT"] {
		let mut req = l.cmd("curl");
		if method == "HEAD" {
			req.arg("--head");
		}
		let code = output(req.args([
			"-q",
			"-sS",
			"--noproxy",
			"*",
			"--max-time",
			"3",
			"--cacert",
			"ca.pem",
			"--cert",
			"alice/cert.pem",
			"--key",
			"alice/key.pem",
			"-o",
			"/dev/null",
			"-w",
			"%{http_code}",
			"-X",
			method,
			&format!("https://{}/api/release", s.addr),
		]));
		assert_eq!(code, b"404", "{method}");
	}
	let form = client.get(HOST);
	client.expect("PUT", HOST, &form, 200);
	assert!(!l.config().contains("release_dir"));
	drop((s, client));
	assert!(l.pair().1.get(HOST)["host"].is_object());
}
