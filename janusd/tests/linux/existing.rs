// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn expire_external() {
	let l = Lab::database();
	l.borg(&["init", "--encryption=none", "./sample"]);
	let pin = l.pin("sample");
	let root = l.base();
	l.mkdir(".janus-trash");
	l.write(
		server::CONFIG,
		format!(
			r#"{}[storage]
existing_root="{root}"
[repository_ids]
sample="{pin}"
"#,
			l.local().replace("/repo\"", "/sample\"")
		),
	);
	let pair = l.pair();
	until(10, || pair.1.get("client/hosts/one/maintenance")["running"] == false);
	let result = pair
		.1
		.expect("DELETE", REPOS, &json!({"name":"sample","confirm":"sample"}), 200);
	assert_eq!(result["removed"], "sample", "{result}");
	l.admin("--trash");
	let dest = l.p(".janus-trash").join(pin);
	assert!(dest.is_dir() && !l.p("sample").exists());
	l.admin("--trash");
	assert!(dest.is_dir());
	fs::write(dest.with_extension("time"), "1").unwrap();
	let mut cfg: toml::Value = toml::from_str(&l.config()).unwrap();
	cfg["retired"]["sample"]["requested"] = toml::Value::Integer(1);
	l.replace(server::CONFIG, toml::to_string(&cfg).unwrap());
	l.admin("--trash");
	assert!(!dest.exists());
}
