// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{BoxError, janus_catalog::tls, janus_client::file::Identity, janus_hive::invite::Ticket};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn validate(key: &str) -> Result<(), BoxError> {
	let ticket = Ticket::parse(key)?;
	janusd::janus_ident::validate_name(&ticket.server)?;
	if URL_SAFE_NO_PAD.decode(&ticket.code)?.len() != 32 || ticket.addr.port() == 0 {
		return Err("invalid ticket".into());
	}
	let ca = Identity::from([("ca.pem".into(), ticket.ca)]);
	tls::connect(&ca, false)?;
	Ok(())
}

#[test]
fn validates_the_issuer_format() {
	let ca = rcgen::generate_simple_self_signed(vec!["issuer".to_owned()]).unwrap();
	let mut ticket = Ticket {
		server: "hive".into(),
		addr: "192.0.2.1:8421".parse().unwrap(),
		ca: ca.cert.pem(),
		code: URL_SAFE_NO_PAD.encode([42; 32]),
	};
	let encoded = |t: &Ticket| URL_SAFE_NO_PAD.encode(serde_json::to_vec(t).unwrap());
	let key = encoded(&ticket);
	assert!(key.starts_with("eyJzZXJ2ZXIiOi"));
	assert!(validate(&key).is_ok());
	assert!(validate("eyJzZXJ2ZXIiOi").is_err());
	ticket.addr.set_port(0);
	assert!(validate(&encoded(&ticket)).is_err());
	ticket.addr.set_port(8421);
	ticket.ca.clear();
	assert!(validate(&encoded(&ticket)).is_err());
	ticket.ca = ca.cert.pem();
	ticket.code = URL_SAFE_NO_PAD.encode([5; 31]);
	assert!(validate(&encoded(&ticket)).is_err());
}
