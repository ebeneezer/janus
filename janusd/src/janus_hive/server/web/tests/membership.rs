// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn require_current_client_pin() {
	let mut c = Server::parse("name='one'\n[clients]\nalice='127.0.0.1'").unwrap();
	let pair = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
	c.members.insert("alice".into(), pair.cert.pem());
	let peer = Counter(Default::default(), devices::fingerprint(pair.cert.der()), false);
	assert_eq!(authorize(&c, &peer), Ok(()));
	let mut replica = peer.clone();
	replica.2 = true;
	assert_eq!(authorize(&c, &replica), Err(Code::FORBIDDEN));
	c.clients.clear();
	assert_eq!(authorize(&c, &peer), Err(Code::FORBIDDEN));
	c.revoked.insert(peer.1.clone());
	assert_eq!(authorize(&c, &peer), Err(Code::FORBIDDEN));
}
