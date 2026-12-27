// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn canonical_fields_and_refuse_lossy_conversions() {
	let mut t = Ticket {
		server: "one".into(),
		host: None,
		addr: "192.0.2.10:8421".parse().unwrap(),
		ca: "-----BEGIN CERTIFICATE-----\r\nMAIA/w==\r\n-----END CERTIFICATE-----\r\n".into(),
		code: B64.encode([245; 32]),
	};
	let mut expected = b"JQR1\x03one\0\x04\xc0\0\x02\x0a\x20\xe5".to_vec();
	expected.extend([245; 32]);
	expected.extend([48, 2, 0, 255]);
	assert!(pack(&t).as_ref() == Some(&expected));
	t.host = Some("one.example".into());
	t.addr = "[2001:db8::9]:8422".parse().unwrap();
	let mut expected = b"JQR1\x03one\x0bone.example\x06".to_vec();
	expected.extend("2001:db8::9".parse::<std::net::Ipv6Addr>().unwrap().octets());
	expected.extend([0x20, 0xe6]);
	expected.extend([245; 32]);
	expected.extend([48, 2, 0, 255]);
	assert!(pack(&t).as_ref() == Some(&expected));
	t.addr = "[fe80::1%7]:8422".parse().unwrap();
	assert!(pack(&t).is_none());
	t.addr = "[::1]:8422".parse().unwrap();
	t.host = Some("a".repeat(256));
	assert!(pack(&t).is_none());
	t.host = None;
	t.code = B64.encode([1; 31]);
	assert!(pack(&t).is_none());
	t.code = B64.encode([1; 32]);
	t.ca = t.ca.repeat(2);
	assert!(pack(&t).is_none());
}
