// SPDX-License-Identifier: GPL-3.0-or-later
use qrcode::{Color, QrCode};

/// Compare every dark cell with the installer ticket without printing either on failure.
pub(in super::super) fn matches_ticket(svg: &str, key: &str) {
	assert!(!svg.contains(key));
	let bytes = expected(key);
	let qr = QrCode::new(&bytes).unwrap();
	assert!(qr.width() < QrCode::new(key).unwrap().width());
	let width = qr.width();
	let expected = qr
		.into_colors()
		.into_iter()
		.enumerate()
		.filter_map(|(i, color)| (color == Color::Dark).then_some(i));
	assert!(cells(svg, width).eq(expected));
}

/// Read dark modules in the order painted by the bootstrap page.
pub(in super::super) fn cells(svg: &str, width: usize) -> impl Iterator<Item = usize> + '_ {
	let path = svg.split_once(" d=\"").unwrap().1.split_once('"').unwrap().0;
	path.split('M').skip(1).flat_map(move |run| {
		let (x, rest) = run.split_once(' ').unwrap();
		let (y, rest) = rest.split_once('h').unwrap();
		let (n, end) = rest.split_once("v1H").unwrap();
		assert!(end == format!("{x}z"));
		let first = y.parse::<usize>().unwrap() * width + x.parse::<usize>().unwrap();
		first..first + n.parse::<usize>().unwrap()
	})
}

pub(in super::super) fn expected(key: &str) -> Vec<u8> {
	use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as b64};
	let t: serde_json::Value = serde_json::from_slice(&b64.decode(key).unwrap()).unwrap();
	let mut bytes = b"JQR1\x03one\0\x04\x7f\0\0\x01".to_vec();
	let addr: std::net::SocketAddr = t["addr"].as_str().unwrap().parse().unwrap();
	bytes.extend(addr.port().to_be_bytes());
	bytes.extend(b64.decode(t["code"].as_str().unwrap()).unwrap());
	let cert = rustls_pemfile::certs(&mut t["ca"].as_str().unwrap().as_bytes())
		.next()
		.unwrap()
		.unwrap();
	bytes.extend_from_slice(cert.as_ref());
	bytes
}
