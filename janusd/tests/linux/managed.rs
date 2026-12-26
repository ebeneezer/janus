// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod interrupted;
mod modern;
fn passphrase() -> String {
	random(32).iter().map(|x| format!("{x:02x}")).collect()
}
pub(super) fn setup() -> Lab {
	let l = Lab::catalog();
	let root = l.base();
	l.mkdir("new");
	l.mkdir("exports");
	l.write("one/borg-pass", passphrase());
	l.indexed(&format!(
		r#"[storage]
repository_root="{root}/new"
key_exports="{root}/exports"
[repository_ids]
sample="{}"
"#,
		l.pin("repo")
	));
	l
}
#[test]
#[ignore = "central DB and Borg"]
fn reuse() {
	if modern::available() {
		return modern::reuse();
	}
	let l = setup();
	let (_server, a) = l.pair();
	let name = "Demo-1.2";
	let ready = |r: &str| until(30, || a.catalog("repositories")["metrics"][r]["generation"].is_string());
	ready("sample");
	let create = || {
		let v = json!({"name":name});
		assert_eq!(a.post(REPOS, &v), v);
		ready(name);
		a.catalog("repositories")["erase"][name].clone()
	};
	let delete = |t: &V| a.expect("DELETE", REPOS, &json!({"name":name,"confirm":t}), 200);
	l.write("new/.trash", "guard");
	let first = create();
	let repo = "new/Demo-1.2";
	let pin = l.pin(repo);
	assert!(delete(&json!(name))["error"].is_string());
	let key = "exports/Demo-1.2.key";
	let data = l.text(key);
	let lock = "new/Demo-1.2/lock.exclusive";
	l.mkdir(lock);
	assert!(delete(&first)["error"].is_string());
	fs::remove_dir(l.p(lock)).unwrap();
	l.write(key, "bad key");
	assert!(delete(&first)["error"].is_string());
	l.write(key, data);
	assert_eq!(l.pin(repo), pin);
	assert_eq!(delete(&first), json!({"removed":name}));
	assert!(!l.p(key).exists() && !l.p(repo).exists());
	assert_eq!(l.text("new/.trash"), "guard");
	assert_eq!(l.sql("SELECT name FROM catalog.repository"), "sample");
	let second = create();
	assert_ne!(first, second);
	assert_ne!(pin, l.pin(repo));
	assert!(delete(&first)["error"].is_string());
	assert_eq!(delete(&second), json!({"removed":name}));
	assert_eq!(l.sql("SELECT name FROM catalog.repository"), "sample");
}
