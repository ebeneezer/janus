// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Lab {
	pub(super) fn database() -> Self {
		let mut l = Self::new();
		l.identities();
		let ca = fs::read(std::env::var_os("JANUS_TEST_PGSSLROOTCERT").expect("PostgreSQL CA path required")).unwrap();
		for path in ["postgres-ca.pem", "one/postgres-ca.pem", "two/postgres-ca.pem"] {
			l.write(path, &ca);
		}
		for node in ["one", "two"] {
			let name = l.dbname(node);
			output(
				l.db_admin("postgres")
					.args(["-c", &format!("CREATE DATABASE {name} TEMPLATE template0")]),
			);
			l.db.push(name.clone());
			let path = l.script(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/sql/state.sql")));
			output(l.db_admin(&name).arg("-c").arg(format!("REVOKE CONNECT ON DATABASE {name} FROM PUBLIC; GRANT CONNECT ON DATABASE {name} TO janus_test_state,janus_test_indexer")).arg("-f").arg(path));
			for key in ["state", "postgres"] {
				l.write(&format!("{node}/{key}"), std::env::var("JANUS_TEST_STATE").unwrap());
			}
		}
		let pass = std::env::var("JANUS_TEST_INDEXER").unwrap();
		for key in ["indexer", "one/indexer"] {
			l.write(key, &pass);
		}
		l
	}
	pub(super) fn psql(&self) -> Command {
		self.db_admin(&self.dbname("one"))
	}
	pub(super) fn sql(&self, stmt: &str) -> String {
		String::from_utf8(output(
			self.psql().args(["-c", &stmt.replace("janusd_", "janus_test_")]),
		))
		.unwrap()
		.trim()
		.to_owned()
	}
}
impl Drop for Lab {
	fn drop(&mut self) {
		for db in &self.db {
			if self
				.db_admin("postgres")
				.args(["-c", &format!("DROP DATABASE {db} WITH (FORCE)")])
				.status()
				.is_ok_and(|s| s.success())
				== false
			{
				eprintln!("Clean up test database {db}");
			}
		}
	}
}
