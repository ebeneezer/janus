// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated HTTPS servers, client and curl"]
fn authorization_and_invalid_frame() {
	let l = lab();
	let (home, a, b) = established(&l);
	let other = lab();
	let (one, _) = install(&other);
	let svg = page(&other, &one);
	let (w, img) = scan::render(&svg);
	assert_eq!(scan::post(&a, "servers", &img, w, false, None), 401);
	let empty = client(&l, "empty.toml");
	assert_eq!(scan::post(&empty, "servers", &img, w, true, None), 409);
	assert_eq!(scan::post(&a, "servers", &[255; 1600], 40, true, None), 422);
	assert_eq!(empty.get(PEERS), json!([]));
	assert_eq!(a.get(PEERS), json!(["home"]));
	assert!(page(&other, &one) == svg);
	drop(one);
	assert_eq!(scan::post(&a, "servers", &img, w, true, None), 503);
	assert_eq!(a.get(PEERS), json!(["home"]));
	drop((home, b));
}

#[test]
#[ignore = "two isolated Hives, disposable SQLite issuer and curl"]
fn client_invitation_cannot_merge_hives() {
	let l = lab();
	let (home, a, b) = established(&l);
	let f = lab();
	let (server, key) = install(&f);
	let member = client(&f, "member.toml");
	member.expect("POST", JOIN, &key, 204);
	let addr = server.addr.clone();
	drop(server);
	f.write(
		SETTINGS,
		format!(
			"{}\n[database]\nbackend='sqlite'\ncatalog='{}/test.sqlite3'\n",
			f.text(SETTINGS),
			f.base()
		),
	);
	let issuer = f.start("one", SETTINGS, addr, false);
	let invitation = member.post("client/invite", &json!("one"));
	let (w, img) = import::pixels(&invitation);
	let code = scan::post(&a, "servers", &img, w, true, None);
	assert!(matches!(code, 409 | 503), "unexpected HTTP {code}");
	for lab in [&l, &f] {
		let cfg: toml::Table = toml::from_str(&lab.text(SETTINGS)).unwrap();
		assert!(!cfg.contains_key("replicas"));
	}
	assert_eq!(a.get(PEERS), json!(["home"]));
	client(&f, "guest.toml").expect("POST", JOIN, &invitation, 204);
	drop((home, b, issuer));
}
