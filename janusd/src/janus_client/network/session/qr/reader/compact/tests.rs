// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use serde_json::Value;

fn fixture() -> Vec<u8> {
	let mut b = b"JQR1\x03one\0\x04\xc0\0\x02\x0a\x20\xe5".to_vec();
	b.extend([245; 32]);
	b.extend([48, 2, 0, 255]);
	b
}

#[test]
fn fields_and_lengths() {
	let bytes = fixture();
	let key = unpack(&bytes).unwrap();
	let t: Value = serde_json::from_slice(&B64.decode(key).unwrap()).unwrap();
	assert_eq!(t["server"], "one");
	assert!(t.get("host").is_none());
	assert_eq!(t["addr"], "192.0.2.10:8421");
	assert!(t["code"] == B64.encode([245; 32]));
	assert!(t["ca"] == "-----BEGIN CERTIFICATE-----\nMAIA/w==\n-----END CERTIFICATE-----\n");
	for end in 0..bytes.len() {
		assert!(unpack(&bytes[..end]).is_none());
	}
	for (i, v) in [
		(0, 0),
		(3, 50),
		(4, 0),
		(4, 255),
		(6, 255),
		(8, 255),
		(9, 3),
		(10, 224),
		(49, 3),
	] {
		let mut bad = bytes.clone();
		bad[i] = v;
		assert!(unpack(&bad).is_none(), "{i}");
	}
	let mut bad = bytes;
	bad.push(0);
	assert!(unpack(&bad).is_none());
}

#[test]
fn ipv6_with_name() {
	let mut b = b"JQR1\x03one\x0bone.example\x06".to_vec();
	b.extend("2001:db8::9".parse::<std::net::Ipv6Addr>().unwrap().octets());
	b.extend([0x20, 0xe6]);
	b.extend([245; 32]);
	b.extend([48, 2, 0, 255]);
	let key = unpack(&b).unwrap();
	let t: Value = serde_json::from_slice(&B64.decode(key).unwrap()).unwrap();
	assert_eq!(t["host"], "one.example");
	assert_eq!(t["addr"], "[2001:db8::9]:8422");
}

#[test]
fn size_limit_applies_to_the_whole_symbol() {
	let mut data = fixture();
	data.truncate(48);
	for size in [2953usize, 2954] {
		let mut packet = data.clone();
		packet.extend([48, 0x82]);
		packet.extend(((size - 52) as u16).to_be_bytes());
		packet.resize(size, 0);
		assert_eq!(unpack(&packet).is_some(), size == 2953);
	}
}

#[test]
fn reject_zero_port() {
	let mut bytes = fixture();
	bytes[14..16].fill(0);
	assert!(unpack(&bytes).is_none());
}
