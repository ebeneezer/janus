// SPDX-License-Identifier: GPL-3.0-or-later
//! Stop an actual client import into a disposable, Janus-managed repository.
use super::*;
use std::os::unix::fs::PermissionsExt;

fn setup() -> (Lab, Node, Node, V) {
	let paths: V = serde_json::from_str(&std::env::var("JANUS_TEST_BACKUP_PATHS").unwrap()).unwrap();
	launch(Lab::new(), paths, 100_000_000_000)
}

fn launch(l: Lab, paths: V, minimum: u64) -> (Lab, Node, Node, V) {
	l.identities();
	fs::set_permissions(l.base(), fs::Permissions::from_mode(0o700)).unwrap();
	let root = l.base();
	l.mkdir("new");
	l.mkdir("exports");
	l.write("one/borg-pass", passphrase());
	l.write(server::CONFIG,format!("name='one'\n[clients]\nalice='127.0.0.1'\n[database]\nbackend='sqlite'\ncatalog='{root}/catalog.sqlite3'\n[indexer]\nenabled=true\ninterval_seconds=900\n[storage]\nrepository_root='{root}/new'\nkey_exports='{root}/exports'\n"));
	let server = l.start("one", server::CONFIG, port(), false);
	let roots = paths
		.as_array()
		.unwrap()
		.iter()
		.map(|p| Path::new(p.as_str().unwrap()).parent().unwrap().to_str().unwrap())
		.collect::<Vec<_>>()
		.join(":");
	l.write(
		"client.toml",
		format!("backup_roots={roots:?}\n[servers]\none='{}'\n", server.addr),
	);
	let a = l.start("alice", "client.toml", port(), true);
	let bytes = a.post("client/backup-size", &paths);
	assert!(bytes.as_str().unwrap().parse::<u64>().unwrap() >= minimum);
	let repo = json!({"name":"sample"});
	assert_eq!(a.post(REPOS, &repo), repo);
	until(30, || {
		generation(&a).is_string() && a.catalog("status")["indexer"]["repositories"]["sample"]["stage"] == "ready"
	});
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"backup","repo":"sample","paths":paths}});
	(l, server, a, task)
}
fn generation(a: &Node) -> V {
	a.catalog("repositories")["metrics"]["sample"]["generation"].take()
}
mod changes;
mod restart;
mod stop;
