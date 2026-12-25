// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn available() -> bool {
	Lab::new().borg(&["--version"]).starts_with(b"borg 2.")
}

pub(super) fn reuse() {
	let l = Lab::database();
	let root = l.base();
	l.mkdir("new");
	l.mkdir("keys");
	l.write("one/borg-pass", passphrase());
	l.index_settings(
		&l.settings("one"),
		&format!(
			r#"[backup]
quota_gb=2
[storage]
repository_root="{root}/new"
key_exports="{root}/keys"
"#
		),
	);
	let (_server, a) = l.pair();
	assert_eq!(a.catalog("repositories")["can_create"], true);
	let create = || a.post(REPOS, &json!({"name":"two"}));
	let delete = |t: &V| a.expect("DELETE", REPOS, &json!({"name":"two","confirm":t}), 200);
	let s = a.get(HOST);
	assert!(s["host"]["backup"].get("quota_gb").is_none());
	assert!(a.expect("PUT", HOST, &s, 200).get("error").is_none());
	assert!(!l.config().contains("quota_gb"));
	let mut old = V::Null;
	for _ in 0..2 {
		assert_eq!(create(), json!({"name":"two"}));
		until(30, || {
			a.catalog("repositories")["metrics"]["two"]["generation"].is_string()
		});
		let pin = a.catalog("repositories")["erase"]["two"].clone();
		assert_ne!(old, pin);
		if old.is_string() {
			assert!(delete(&old)["error"].is_string());
		}
		assert!(l.text("new/two/config/config").contains("encryption = aes256-ocb"));
		let key = l.text("keys/two.key");
		l.write("keys/two.key", "wrong id");
		assert!(delete(&pin)["error"].is_string());
		l.write("keys/two.key", key);
		l.mkdir("new/two/locks/busy");
		assert!(delete(&pin)["error"].is_string());
		fs::remove_dir(l.p("new/two/locks/busy")).unwrap();
		assert_eq!(delete(&pin), json!({"removed":"two"}));
		assert!(!l.p("keys/two.key").exists() && !l.p("new/two").exists());
		assert_eq!(l.sql("TABLE catalog.repository"), "");
		old = pin;
	}
}
