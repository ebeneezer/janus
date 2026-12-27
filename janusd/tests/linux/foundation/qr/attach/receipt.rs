// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const ID: &str = "0123456789abcdef0123456789abcdef";

fn receipt(n: &Node, auth: bool, id: &str) -> String {
	let mut c = if auth { n.curl() } else { n.anonymous() };
	let out = c
		.args([
			"-sS",
			"-m",
			"5",
			"-w",
			":%{http_code}",
			"-H",
			&format!("Janus-Import: {id}"),
			&format!("https://{}/api/client/servers/qr", n.addr),
		])
		.output()
		.unwrap();
	assert!(out.status.success());
	String::from_utf8(out.stdout).unwrap()
}

#[test]
#[ignore = "isolated HTTPS servers, client and curl"]
fn lost_confirmation() {
	let l = lab();
	let (_home, a, b) = established(&l);
	let other = lab();
	let (one, _) = install(&other);
	let (w, img) = scan::render(&page(&other, &one));
	let add = || scan::with_id(&a, "servers", &img, w, true, None, Some(ID));
	assert_eq!(receipt(&a, true, ID), ":404");
	assert_eq!(receipt(&a, true, "broken"), ":400");
	assert_eq!(add(), 200);
	closed(&other, &one);
	assert!(receipt(&a, false, ID).ends_with(":401"));
	assert_eq!(receipt(&b, true, ID), ":404");
	assert_eq!(receipt(&a, true, ID), "\"one\":200");
	assert_eq!(add(), 409);
	assert_eq!(receipt(&a, true, ID), "\"one\":200");
	until(30, || a.get(PEERS) == json!(["home", "one"]));
	let fresh = persistence::client(&l, ALICE, a);
	both(&fresh);
	assert_eq!(receipt(&fresh, true, ID), ":404");
}
