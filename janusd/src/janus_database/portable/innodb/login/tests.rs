// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use sqlx::mysql::{MySqlConnectOptions, MySqlSslMode};
#[test]
fn innodb_endpoints() -> Result<()> {
	let mut d = Database {
		backend: Some(crate::configuration::Backend::Mariadb),
		host: "db.example.org".into(),
		user: "a%b@c".into(),
		port: 3306,
		catalog: "index1".into(),
		state: "state1".into(),
		..Database::default()
	};
	d.validate()?;
	assert!(options_with(&d, &d.catalog, None).is_err());
	let tcp = options_with(&d, &d.catalog, Some(b"abc%2f#?+@".to_vec()))?;
	let opts = MySqlConnectOptions::from_url(&tcp.database_url)?;
	assert!(matches!(opts.get_ssl_mode(), MySqlSslMode::VerifyIdentity));
	assert_eq!(opts.get_host(), d.host);
	assert_eq!(opts.get_port(), 3306);
	assert_eq!(opts.get_username(), d.user);
	assert_eq!(opts.get_database(), Some("index1"));
	assert_eq!(tcp.database_url.password(), Some("abc%252f%23%3F+%40"));
	d.host = "/tmp/test #2.sock".into();
	let local = options_with(&d, &d.state, None)?;
	let opts = MySqlConnectOptions::from_url(&local.database_url)?;
	assert_eq!(opts.get_socket().unwrap().to_str(), Some(d.host.as_str()));
	assert_eq!(opts.get_database(), Some("state1"));
	assert!(matches!(opts.get_ssl_mode(), MySqlSslMode::Disabled));
	d.backend = Some(Backend::Mysql);
	let local = options_with(&d, &d.state, None)?;
	let opts = MySqlConnectOptions::from_url(&local.database_url)?;
	assert!(matches!(opts.get_ssl_mode(), MySqlSslMode::Required));
	Ok(())
}
