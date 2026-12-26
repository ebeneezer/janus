// SPDX-License-Identifier: GPL-3.0-or-later
use super::{QrCode, decode};
use qrcode::Color;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Vary the payload without embedding an actual invitation.
pub(super) fn sample() -> String {
	let mut key = String::from("eyJzZXJ2ZXIiOi");
	let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
	for index in 0..121 {
		let mut hash = DefaultHasher::new();
		index.hash(&mut hash);
		for b in hash.finish().to_le_bytes() {
			key.push(alphabet[(b % 64) as usize] as char);
		}
	}
	key
}

/// Sample one or more differently oriented symbols against a brightness gradient.
pub(super) fn scan(codes: &[(&QrCode, f32)], pitch: f32, contrast: f32) -> Option<String> {
	let side = (codes[0].0.width() as f32 * pitch * 1.72).ceil() as usize;
	let width = side * codes.len();
	let mut pixels = vec![0; width * side];
	for (column, &(qr, angle)) in codes.iter().enumerate() {
		let size = qr.width() as f32;
		let (sin, cos) = angle.to_radians().sin_cos();
		for i in 0..side * side {
			let x = (i % side) as f32 - side as f32 / 2.;
			let y = (i / side) as f32 - side as f32 / 2.;
			let scale = pitch + 0.11 * x / size;
			let u = ((cos * x + sin * y) / scale + size / 2.).floor();
			let v = ((cos * y - sin * x) / scale + size / 2.).floor();
			let inside = (0.0..size).contains(&u) && (0.0..size).contains(&v);
			let dark = inside && qr[(u as usize, v as usize)] == Color::Dark;
			let light = 128. + 0.4 * contrast * x / side as f32;
			pixels[i / side * width + column * side + i % side] =
				(light + if dark { -contrast / 2. } else { contrast / 2. }) as u8;
		}
	}
	pixels[0] = 0;
	pixels[1] = 255;
	decode(width, side, pixels)
}
