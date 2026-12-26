// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated client settings, restart and inaccessible CA"]
fn provider_change() {
	let l = Lab::new();
	let cfg = "client.toml";
	l.write(cfg, "");
	let addr = port();
	let path = "client/https";
	let client = l.start("", cfg, addr.clone(), true);
	let start = client.get(path);
	assert_eq!(start["settings"]["mode"], "automatic");
	let before = l.text(cfg);
	for bad in [
		json!({"mode":"custom","host":HOSTNAME,"directory":"http://localhost/dir","terms":true}),
		json!({"mode":"letsencrypt","host":HOSTNAME}),
		json!({"mode":"existing","host":HOSTNAME,"fullchain":"relative","privkey":"/missing"}),
	] {
		client.expect("PUT", path, &json!({"revision":start["revision"],"settings":bad}), 400);
	}
	assert_eq!(l.text(cfg), before);
	let change = json!({"revision":start["revision"],"settings":{"mode":"custom","host":HOSTNAME,
 "directory":"https://127.0.0.1:1/dir","terms":true,"zone":"a".repeat(32),"token":"sensitive-placeholder"}});
	let saved = client.expect("PUT", path, &change, 200);
	assert_eq!(saved["has_token"], true);
	assert!(saved["settings"].get("token").is_none());
	client.expect("PUT", path, &change, 409);
	until(6, || client.get(path)["status"].as_str().unwrap().contains("failed"));
	drop(client);
	let client = l.start("", cfg, addr, true);
	let again = client.get(path);
	assert_eq!(saved["revision"], again["revision"]);
	assert_eq!(again["expires"], start["expires"]);
	assert_eq!(again["url"], start["url"]);
	assert!(!again.to_string().contains("sensitive-placeholder"));
}
