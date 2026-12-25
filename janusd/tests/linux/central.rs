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
	pub(super) fn db_admin(&self, db: &str) -> Command {
		let mut c = self.cmd("psql");
		c.env("PGPASSWORD", std::env::var("JANUS_TEST_OWNER").unwrap())
			.env("PGCONNECT_TIMEOUT", "5")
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
