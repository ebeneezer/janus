// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn persistent_sessions_are_scoped() {
	let sessions = |key: &str| {
		let mut config = file::Client::default();
		config.servers.insert("one".into(), "127.0.0.1:8421".parse().unwrap());
		config.identity.insert("key.pem".into(), key.into());
		Sessions::new(&config).unwrap()
	};
	let mut headers = HeaderMap::new();
	let cookie = sessions("client").cookie("local", 8420, 100);
	assert!(cookie.contains("Secure; HttpOnly; SameSite=Strict; Path=/api/"));
	let value = cookie.split_once(';').unwrap().0.parse().unwrap();
	headers.insert("cookie", value);
	let check = |key, scope, port, time| sessions(key).check(&headers, scope, port, time).is_some();
	assert!(check("client", "local", 8420, 200));
	assert!(!check("other", "local", 8420, 200));
	assert!(!check("client", "elsewhere", 8420, 200));
	assert!(!check("client", "local", 8422, 200));
	assert!(!check("client", "local", 8420, 100 + 30 * 86400));
}
