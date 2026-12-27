// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use toml_edit::{DocumentMut, value};

pub(super) const ALICE: &str = "alice.toml";
pub(super) const BOB: &str = "bob.toml";

/// Compare the device credentials without printing private keys on failure.
pub(super) fn identity(l: &Lab, file: &str) -> [String; 3] {
	let cfg: toml::Table = toml::from_str(&l.text(file)).unwrap();
	["cert.pem", "key.pem", "ca.pem"].map(|k| cfg["identity"][k].as_str().unwrap().to_owned())
}

/// Join Alice normally. Pre-provision Bob because /invite requires a database.
pub(super) fn established(l: &Lab) -> (Node, Node, Node) {
	let (server, key) = launch_as(l, "home");
	client(l, ALICE).expect("POST", JOIN, &key, 204);
	let addr = server.addr.clone();
	drop(server);
	let pin = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
	let mut home: DocumentMut = l.text(SETTINGS).parse().unwrap();
	home["clients"]["bob"] = value("127.0.0.1");
	home["members"]["bob"] = value(pin.cert.pem());
	l.write(SETTINGS, home.to_string());
	let mut bob = DocumentMut::new();
	bob["servers"]["home"] = value(&addr);
	bob["identity"]["cert.pem"] = value(pin.cert.pem());
	bob["identity"]["key.pem"] = value(pin.signing_key.serialize_pem());
	bob["identity"]["ca.pem"] = value(identity(l, ALICE)[2].clone());
	l.write(BOB, bob.to_string());
	let home = l.start("one", SETTINGS, addr, false);
	let [a, b] = [ALICE, BOB].map(|file| {
		let mut n = l.unpaired(file);
		n.hive_ca();
		n.authorize(l.daemon("", file));
		assert_eq!(n.get(PEERS), json!(["home"]));
		assert_eq!(n.get(HOME)["host"]["name"], "home");
		n
	});
	assert!(a.hive_ca() == b.hive_ca());
	(home, a, b)
}
