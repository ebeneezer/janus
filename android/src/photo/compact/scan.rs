// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use qrcode::{Color, QrCode};

#[test]
fn camera_restores_entire_certificate_and_nonce() {
	let root = rcgen::generate_simple_self_signed(vec!["one.example".into()])
		.unwrap()
		.cert;
	let mut data = b"JQR1\x03one\x0bone.example\x04\xc0\0\x02\x0a\x20\xe5".to_vec();
	data.extend(224..=255);
	data.extend_from_slice(root.der());
	let qr = QrCode::new(&data).unwrap();
	let w = (qr.width() + 10) * 5;
	let mut pixels = vec![255; w * w];
	for y in 25..w - 25 {
		for x in 25..w - 25 {
			if qr[(x / 5 - 5, y / 5 - 5)] == Color::Dark {
				pixels[y * w + x] = 0;
			}
		}
	}
	let key = super::super::super::decode::decode(w, w, pixels).unwrap();
	let t: Value = serde_json::from_slice(&B64.decode(&key).unwrap()).unwrap();
	assert_eq!(t["server"], "one");
	assert_eq!(t["host"], "one.example");
	assert_eq!(t["addr"], "192.0.2.10:8421");
	assert!(t["ca"] == root.pem());
	assert!(t["code"] == B64.encode((224..=255).collect::<Vec<u8>>()));
	assert!(qr.width() < QrCode::new(key).unwrap().width());
}
