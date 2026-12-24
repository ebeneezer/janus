// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn database() -> Self {
		let mut l = Lab::new();
		output(l.cmd("initdb").args(["-D", "db", "-A", "trust", "-U", "lab"]));
		output(l.cmd("pg_ctl").args([
			"-D",
			"db",
			"-l",
			"lab.log",
			"-o",
			&format!("-k {} -h ''", l.base()),
			"-w",
			"start",
		]));
		l.db = true;
		output(l.cmd("psql").args([
			"-X",
			"-v",
			"ON_ERROR_STOP=1",
			"-d",
			"postgres",
			"-c",
			"CREATE ROLE janusd_state LOGIN",
		]));
		for name in ["one", "two"] {
			output(l.cmd("createdb").arg(name));
			output(l.cmd("psql").args([
				"-Xq",
				"-v",
				"ON_ERROR_STOP=1",
				"-d",
				name,
				"-f",
				concat!(env!("CARGO_MANIFEST_DIR"), "/sql/state.sql"),
			]));
		}
		l.identities();
		l
	}
	pub(super) fn psql(&self) -> Command {
		let mut c = self.cmd("psql");
		c.args(["-XAtq", "-v", "ON_ERROR_STOP=1", "-d", "one"]);
		c
	}
	pub(super) fn sql(&self, stmt: &str) -> String {
		String::from_utf8(output(self.psql().args(["-c", stmt])))
			.unwrap()
			.trim()
			.to_owned()
	}
}
impl Drop for Lab {
	fn drop(&mut self) {
		if self.db {
			let _ = self
				.cmd("pg_ctl")
				.args(["-D", "db", "-m", "fast", "-w", "stop"])
				.output();
		}
	}
}
