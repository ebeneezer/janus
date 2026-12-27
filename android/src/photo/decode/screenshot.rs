// SPDX-License-Identifier: GPL-3.0-or-later
use super::{QrCode, decode, frame};
#[test]
fn photo_import_after_android_downsampling() {
	// A tall POCO screenshot at half scale with the browser bars still visible.
	let key = frame::sample();
	let code = QrCode::new(&key).unwrap();
	let (w, h) = (640, 1386);
	let mut image = vec![255; w * h];
	image[..64 * w].fill(32);
	image[w * (h - 30)..].fill(0);
	for y in 0..code.width() * 5 {
		for x in 0..code.width() * 5 {
			if code[(x / 5, y / 5)] == qrcode::Color::Dark {
				image[(y + 410) * w + x + 27] = 0;
			}
		}
	}
	assert_eq!(decode(w, h, image), Some(key));
}
