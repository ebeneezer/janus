// SPDX-License-Identifier: GPL-3.0-or-later
use super::{QrCode, decode, frame};

/// Draw an aligned symbol into a grayscale screen capture.
pub(super) fn draw(code: &QrCode, pixels: &mut [u8], width: usize, left: usize, top: usize, scale: usize) {
	for y in 0..code.width() * scale {
		for x in 0..code.width() * scale {
			if code[(x / scale, y / scale)] == qrcode::Color::Dark {
				pixels[(y + top) * width + x + left] = 0;
			}
		}
	}
}

#[test]
fn photo_import_after_android_downsampling() {
	// A tall POCO screenshot at half scale with the browser bars still visible.
	let key = frame::sample();
	let code = QrCode::new(&key).unwrap();
	let (w, h) = (640, 1386);
	let mut image = vec![255; w * h];
	image[..64 * w].fill(32);
	image[w * (h - 30)..].fill(0);
	draw(&code, &mut image, w, 27, 410, 5);
	assert_eq!(decode(w, h, image), Some(key));
}
