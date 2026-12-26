// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{BoxError, janus_catalog::tls, janus_client::file::Identity, janus_hive::invite::Ticket};
#[cfg(test)]
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn validate(key: &str) -> Result<(), BoxError> {
	let ticket = Ticket::parse(key)?;
	let ca = Identity::from([("ca.pem".into(), ticket.ca)]);
	tls::connect(&ca, false)?;
	Ok(())
}

#[test]
fn validates_the_issuer_format() {
	let ca = rcgen::generate_simple_self_signed(vec!["issuer".to_owned()]).unwrap();
	let mut ticket = Ticket {
		server: "hive".into(),
		host: None,
		addr: "192.0.2.1:8421".parse().unwrap(),
		ca: ca.cert.pem(),
		code: URL_SAFE_NO_PAD.encode([42; 32]),
	};
	let encoded = |t: &Ticket| URL_SAFE_NO_PAD.encode(serde_json::to_vec(t).unwrap());
	let key = encoded(&ticket);
	assert!(key.starts_with("eyJzZXJ2ZXIiOi"));
	assert!(validate(&key).is_ok());
	assert!(Ticket::parse(&key).unwrap().host.is_none());
	ticket.host = Some("hive.example.org".into());
	let located = encoded(&ticket);
	assert!(validate(&located).is_ok());
	assert_eq!(Ticket::parse(&located).unwrap().host, ticket.host);
	for host in [
		"",
		"hive",
		"192.0.2.3",
		"hive.example.org:8421",
		"https://hive.example.org",
	] {
		ticket.host = Some(host.into());
		assert!(validate(&encoded(&ticket)).is_err());
	}
	ticket.host = None;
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
