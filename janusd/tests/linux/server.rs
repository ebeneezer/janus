// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) const CONFIG: &str = "one/server.toml";
impl Lab {
	pub(super) fn settings(&self, who: &str) -> String {
		let dsn = format!("host={} dbname={who} user=janusd_state", self.base());
		format!(
			r#"name="{who}"
borg_version="1"
[clients]
alice="127.0.0.1"
bob="127.0.0.1"
[database]
catalog="{dsn}"
state="{dsn}"
"#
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
