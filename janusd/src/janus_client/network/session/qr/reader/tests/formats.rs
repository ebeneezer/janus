// SPDX-License-Identifier: GPL-3.0-or-later
use super::{QrCode, decode, screenshot::draw};
use crate::janus_hive::invite::Ticket;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};

fn scan(data: &[u8]) -> String {
	let qr = QrCode::new(data).unwrap();
	let w = (qr.width() + 10) * 5;
	let mut pixels = vec![255; w * w];
	draw(&qr, &mut pixels, w, 25, 25, 5);
	decode(w, w, pixels).unwrap()
}

#[test]
fn both_formats_restore_the_same_issuer_and_nonce() {
	let root = rcgen::generate_simple_self_signed(vec!["one.example".into()])
		.unwrap()
		.cert;
	let mut data = b"JQR1\x03one\x0bone.example\x04\xc0\0\x02\x0a\x20\xe5".to_vec();
	data.extend(224..=255);
	data.extend_from_slice(root.der());
	let key = scan(&data);
	let t = Ticket::parse(&key).unwrap();
	assert_eq!(t.server, "one");
	assert_eq!(t.host.as_deref(), Some("one.example"));
	assert_eq!(t.addr.to_string(), "192.0.2.10:8421");
	assert!(t.ca == root.pem());
	assert!(t.code == B64.encode((224..=255).collect::<Vec<u8>>()));
	assert!(scan(key.as_bytes()) == key);
}
