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
