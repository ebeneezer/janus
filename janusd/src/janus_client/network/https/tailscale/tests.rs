// SPDX-License-Identifier: GPL-3.0-or-later
use super::status::name;

const STATUS: &str = r#"{
	"BackendState":"Running", "TUN":true, "TailscaleIPs":["100.70.0.5"],
	"CurrentTailnet":{"MagicDNSEnabled":true,"MagicDNSSuffix":"tail.test"},
	"Self":{"DNSName":"client.tail.test.","Online":true},
	"CertDomains":["extra.tail.test","client.tail.test"]
}"#;

#[test]
fn exact_name_and_local_binding() {
	for ip in ["100.70.0.5", "0.0.0.0", "::"] {
		assert_eq!(
			name(STATUS.as_bytes(), ip.parse().unwrap()).as_deref(),
			Some("client.tail.test")
		);
	}
	for ip in ["127.0.0.1", "::1", "100.70.0.4", "192.0.2.1"] {
		assert!(name(STATUS.as_bytes(), ip.parse().unwrap()).is_none());
	}
	let v6 = STATUS.replace("100.70.0.5", "fd00::7");
	assert!(name(v6.as_bytes(), "0.0.0.0".parse().unwrap()).is_none());
	assert!(name(v6.as_bytes(), "fd00::7".parse().unwrap()).is_some());
}

#[test]
fn no_inference() {
	for (from, to) in [
		("Running", "Stopped"),
		("TUN\":true", "TUN\":false"),
		("Online\":true", "Online\":false"),
		("MagicDNSEnabled\":true", "MagicDNSEnabled\":false"),
		("\"tail.test\"", "\"wrong.test\""),
		("client.tail.test.", "elsewhere.tail.test."),
		("client.tail.test\"", "other.tail.test\""),
		("[\"extra.tail.test\",\"client.tail.test\"]", "null"),
		("client.tail.test", "client/escape.tail.test"),
	] {
		let data = STATUS.replace(from, to);
		assert!(name(data.as_bytes(), "::".parse().unwrap()).is_none(), "{from}");
	}
}
