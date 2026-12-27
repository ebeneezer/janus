// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated installer, SQLite, Borg and curl"]
fn last_client_removed_with_repository() {
	let l = lab();
	let (server, key) = install(&l);
	let first = page(&l, &server);
	let a = client(&l, "a.toml");
	a.expect("POST", JOIN, &key, 204);
	let addr = server.addr.clone();
	drop(server);
	let root = l.base();
	l.mkdir("keys");
	l.mkdir("repos");
	l.write("one/borg-pass", "disposable test");
	l.write(SETTINGS, format!("{}\n[database]\nbackend='sqlite'\ncatalog='{root}/db.sqlite3'\n[storage]\nrepository_root='{root}/repos'\nkey_exports='{root}/keys'\n", l.text(SETTINGS)));
	let start = || l.start("one", SETTINGS, addr.clone(), false);
	let server = start();
	let repo = json!({"name":"sample"});
	assert_eq!(a.post(REPOS, &repo), repo);
	let exported = l.text("keys/sample.key");
	let pending = a.post("client/invite", &json!("one"));
	closed(&l, &server);
	let mut cfg: toml::Table = toml::from_str(&l.text(SETTINGS)).unwrap();
	cfg.remove("clients");
	cfg.remove("members");
	l.replace(SETTINGS, toml::to_string(&cfg).unwrap());
	until(8, || l.text(SETTINGS).contains("revoked"));
	let b = client(&l, "b.toml");
	let reopened = page(&l, &server);
	assert!(first != reopened);
	https::restricted(&l, &server);
	b.expect("POST", JOIN, &pending, 400);
	a.bytes("GET", "api/client/hosts/one", None, 502);
	let saved = l.text(SETTINGS);
	drop(server);
	let server = start();
	assert!(page(&l, &server) != reopened);
	a.bytes("GET", "api/client/hosts/one", None, 502);
	let after: toml::Table = toml::from_str(&saved).unwrap();
	assert_eq!(after["revoked"].as_array().unwrap().len(), 1);
	for k in ["repositories", "repository_ids"] {
		assert!(after[k] == cfg[k]);
	}
	assert!(l.text(SETTINGS) == saved && l.p("repos/sample").is_dir() && l.text("keys/sample.key") == exported);
}
