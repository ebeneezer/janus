// SPDX-License-Identifier: GPL-3.0-or-later
use super::decode;
use qrcode::{Color, QrCode};

fn ticket() -> String {
	format!("eyJzZXJ2ZXIiOi{}", "cV7_-x0Q".repeat(121))
}

fn scan(key: &str, angle: f32, copies: usize) -> Option<String> {
	let qr = QrCode::new(key).unwrap();
	let size = qr.width() as f32;
	let side = (size * 8.) as usize;
	let width = copies * side;
	let (sin, cos) = angle.to_radians().sin_cos();
	let mut pixels = Vec::with_capacity(width * side);
	for i in 0..width * side {
		let x = (i % side) as f32 - side as f32 / 2.;
		let y = (i / width) as f32 - side as f32 / 2.;
		let scale = 5. + 0.06 * x / size;
		let u = ((cos * x + sin * y) / scale + size / 2.).floor();
		let v = ((cos * y - sin * x) / scale + size / 2.).floor();
		let inside = (0.0..size).contains(&u) && (0.0..size).contains(&v);
		let dark = inside && qr[(u as usize, v as usize)] == Color::Dark;
		let light = 65. * x / side as f32;
		pixels.push((if dark { 45. } else { 215. } + light) as u8);
	}
	decode(width, side, pixels)
}

#[test]
fn dense_invitation_at_an_angle() {
	let key = ticket();
	assert_eq!(key.len(), 982);
	for angle in [0., 13., 90., 203., 267.] {
		assert_eq!(scan(&key, angle, 1).as_ref(), Some(&key));
	}
}

#[test]
fn rejects_invalid_or_ambiguous_photos() {
	assert!(scan(&ticket(), 0., 2).is_none());
	assert!(scan("https://example.org", 3., 1).is_none());
	assert!(scan("eyJzZXJ2ZXIiOi+", 0., 1).is_none());
	assert!(decode(100, 100, vec![255; 10000]).is_none());
	assert!(decode(100, 100, vec![]).is_none());
	assert!(decode(2401, 100, vec![0; 240100]).is_none());
	assert!(decode(usize::MAX, 2, vec![]).is_none());
}
