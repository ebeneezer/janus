// SPDX-License-Identifier: GPL-3.0-or-later
//! Isolated storage. A scoped test socket is the only optional external endpoint.
use super::*;
use tempfile::TempDir;
pub(crate) async fn settings() -> Vec<(TempDir, Server)> {
	let tmp = tempfile::Builder::new()
		.permissions(<std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(
			0o700,
		))
		.tempdir()
		.unwrap();
	let d = Database {
		backend: Some(Backend::Sqlite),
		catalog: tmp.path().join("Janus #1 %20.sqlite3").to_str().unwrap().into(),
		..Database::default()
	};
	let mut labs = vec![(tmp, d)];
	for (key, backend) in [
		("JANUS_TEST_MARIA_SOCKET", Backend::Mariadb),
		("JANUS_TEST_MYSQL_SOCKET", Backend::Mysql),
	] {
		let Ok(host) = std::env::var(key) else { continue };
		assert!(host.starts_with('/'));
		let tmp = tempfile::Builder::new()
			.permissions(<std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(
				0o700,
			))
			.tempdir()
			.unwrap();
		let suffix = tmp
			.path()
			.file_name()
			.unwrap()
			.to_string_lossy()
			.replace('.', "")
			.to_ascii_lowercase();
		let d = Database {
			backend: Some(backend),
			host,
			port: 3306,
			user: "janus_lab".into(),
			catalog: format!("jtest{suffix}_catalog"),
			state: format!("jtest{suffix}_state"),
			..Database::default()
		};
		labs.push((tmp, d));
	}
	let mut out = Vec::new();
	for (tmp, database) in labs {
		setup(&database).await.unwrap();
		out.push((
			tmp,
			Server {
				name: "lab".into(),
				database,
				..Default::default()
			},
		));
	}
	out
}

// Wait for SQL disconnects before the test runtime shuts down.
pub(super) static CLOSING: std::sync::LazyLock<tokio::sync::watch::Sender<()>> =
	std::sync::LazyLock::new(|| tokio::sync::watch::channel(()).0);
pub(crate) async fn drain() {
	CLOSING.closed().await;
}
