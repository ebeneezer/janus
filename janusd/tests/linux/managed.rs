// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and encrypted Borg 1.4"]
fn provision() {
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
	let (s, a) = l.pair();
	let name = "Demo-1.2";
	let original = l.text("repo/config");
	assert_eq!(a.catalog("repositories")["can_create"], true);
	symlink(l.p("repo"), l.p("new/exists")).unwrap();
	let create = |v: &str| a.post(REPOS, &json!({"name":v}));
	for bad in ["..", "test/sub", "sample", "SAMPLE", "exists", "bad?"] {
		assert!(create(bad).get("error").is_some());
	}
	policy::configure(&a);
	assert_eq!(create(name), json!({"name":name}));
	assert!(create(name).get("error").is_some());
	encrypted::check(&l, &a, name);
	assert_eq!(l.text("repo/config"), original);
	retention::prune(&l, &a, name);
	maintenance::check(&l, &a, name);
	policy::remove(&l, &a, name);
	drop(a);
	drop(s);
	expiry::check(&l);
}
