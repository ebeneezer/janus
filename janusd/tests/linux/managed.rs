// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn setup() -> Lab {
	let l = Lab::catalog();
	let root = l.base();
	let pin = l.pin("repo");
	l.mkdir("new");
	l.mkdir("exports");
	let secret = random(32).iter().map(|x| format!("{x:02x}")).collect::<String>();
	l.write("one/borg-pass", secret);
	l.indexed(&format!(
		r#"[storage]
repository_root="{root}/new"
key_exports="{root}/exports"
[repository_ids]
sample="{pin}"
"#
	));
	l
}
#[test]
#[ignore = "private PostgreSQL and empty managed repositories"]
fn reuse() {
	let l = setup();
	let (_server, a) = l.pair();
	let name = "Demo-1.2";
	let create = || {
		assert_eq!(a.post(REPOS, &json!({"name":name})), json!({"name":name}));
		until(30, || {
			a.catalog("repositories")["metrics"][name]["generation"].is_string()
		});
		a.catalog("repositories")["erase"][name].clone()
	};
	let delete = |token: &V| a.expect("DELETE", REPOS, &json!({"name":name,"confirm":token}), 200);
	let first = create();
	let pin = l.pin("new/Demo-1.2");
	assert!(first.is_string() && delete(&json!(name))["error"].is_string());
	let key = "exports/Demo-1.2.key";
	let data = l.text(key);
	l.mkdir("new/Demo-1.2/lock.exclusive");
	assert!(delete(&first)["error"].is_string());
	fs::remove_dir(l.p("new/Demo-1.2/lock.exclusive")).unwrap();
	l.write(key, "bad key");
	assert!(delete(&first)["error"].is_string());
	l.write(key, data);
	assert_eq!(l.pin("new/Demo-1.2"), pin);
	assert_eq!(delete(&first), json!({"removed":name}));
	assert!(!l.p(key).exists() && !l.p("new/Demo-1.2").exists());
	assert!(!l.p(&format!("new/.trash/{pin}")).exists());
	assert_eq!(
		l.sql("SELECT count(*) FROM catalog.repository WHERE name='Demo-1.2'"),
		"0"
	);
	let second = create();
	assert_ne!(first, second);
	assert_ne!(pin, l.pin("new/Demo-1.2"));
	assert!(delete(&first)["error"].is_string());
	assert_eq!(delete(&second), json!({"removed":name}));
	assert_eq!(
		l.sql("SELECT count(*) FROM catalog.repository WHERE name='sample'"),
		"1"
	);
}
