// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn credentials() -> Self {
		let l = Self::new();
		l.identities();
		let pass = std::env::var("JANUS_TEST_SERVER").unwrap();
		for node in ["one", "two"] {
			l.write(&format!("{node}/database"), &pass);
		}
		l
	}
	pub(super) fn database() -> Self {
		let mut l = Self::credentials();
		for node in ["one", "two"] {
			let name = l.dbname(node);
			output(l.db_admin("postgres").args([
				"-c",
				&format!("CREATE DATABASE {name} OWNER janus_test_server TEMPLATE template0"),
			]));
			l.db.push(name.clone());
			let mut cmd = l.as_server(node);
			cmd.args([
				"-c",
				&format!("REVOKE ALL ON DATABASE {name} FROM PUBLIC"),
				"-f",
				&format!("{ROOT}/sql/state.sql"),
			]);
			Self::schema(&mut cmd);
			output(&mut cmd);
		}
		l
	}
	fn as_server(&self, node: &str) -> Command {
		let mut c = self.db_admin(&self.dbname(node));
		c.args(["-c", "SET ROLE janus_test_server"]);
		c
	}
	pub(super) fn psql(&self) -> Command {
		self.as_server("one")
	}
	pub(super) fn sql(&self, stmt: &str) -> String {
		self.sql_at("one", stmt)
	}
	pub(super) fn sql_at(&self, node: &str, stmt: &str) -> String {
		String::from_utf8(output(self.as_server(node).args(["-c", stmt])))
			.unwrap()
			.trim()
			.to_owned()
	}
}
impl Drop for Lab {
	fn drop(&mut self) {
		for db in &self.db {
			if !self
				.db_admin("postgres")
				.args(["-c", &format!("DROP DATABASE {db} WITH (FORCE)")])
				.status()
				.is_ok_and(|s| s.success())
			{
				eprintln!("Clean up test database {db}");
			}
		}
	}
}
