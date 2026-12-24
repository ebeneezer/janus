// SPDX-License-Identifier: GPL-3.0-or-later
//! Test-only roles on the central server. No local cluster or live database names.
use super::*;
pub(super) fn host() -> String {
	let ip: std::net::IpAddr = std::env::var("JANUS_TEST_PGHOST")
		.expect("central PostgreSQL address required")
		.parse()
		.unwrap();
	assert!(!ip.is_loopback() && !ip.is_unspecified());
	ip.to_string()
}
impl Lab {
	pub(super) fn dbname(&self, node: &str) -> String {
		let suffix = self
			.root
			.path()
			.file_name()
			.unwrap()
			.to_str()
			.unwrap()
			.trim_start_matches('.');
		assert!(suffix.bytes().all(|c| c.is_ascii_alphanumeric()));
		assert!(matches!(node, "one" | "two"));
		format!("janus_test_{}_{node}", suffix.to_lowercase())
	}
	pub(super) fn dsn(&self, node: &str, role: &str) -> String {
		format!("host={} dbname={} user=janus_test_{role}", host(), self.dbname(node))
	}
	pub(super) fn script(&self, path: &Path) -> PathBuf {
		let sql = fs::read_to_string(path)
			.unwrap()
			.replace("janusd_", "janus_test_")
			.replace(
				"../../src/janus_index/clocks.sql",
				concat!(env!("CARGO_MANIFEST_DIR"), "/src/janus_index/clocks.sql"),
			);
		let file = self.root.path().join(path.file_name().unwrap());
		fs::write(&file, sql).unwrap();
		file
	}
	pub(super) fn db_admin(&self, db: &str) -> Command {
		let mut c = self.cmd("psql");
		c.env("PGPASSWORD", std::env::var("JANUS_TEST_OWNER").unwrap())
			.env("PGCONNECT_TIMEOUT", "5")
			.env("PGSSLMODE", "verify-full")
			.env("PGGSSENCMODE", "disable")
			.env("PGSSLROOTCERT", self.p("postgres-ca.pem"))
			.args([
				"-XAtq",
				"-v",
				"ON_ERROR_STOP=1",
				"-h",
				&host(),
				"-U",
				"janus_test_owner",
				"-d",
				db,
			]);
		c
	}
}
