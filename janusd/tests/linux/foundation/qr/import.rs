// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod web;

/// Render a compact invitation for the loopback issuer named one.
pub(super) fn pixels(key: &V) -> (usize, Vec<u8>) {
	let ticket = https::matrix::expected(key.as_str().unwrap());
	let qr = qrcode::QrCode::new(ticket).unwrap();
	let w = (qr.width() + 8) * 5;
	let mut img = vec![255; w * w];
	for y in 20..w - 20 {
		for x in 20..w - 20 {
			if qr[(x / 5 - 4, y / 5 - 4)] == qrcode::Color::Dark {
				img[y * w + x] = 0;
			}
		}
	}
	(w, img)
}

#[test]
#[ignore = "isolated installer image before any browser has been trusted"]
fn installer_png() {
	let l = lab();
	let (server, key) = install(&l);
	let (w, img) = pixels(&key);
	let n = l.unpaired("image.toml");
	let mut png = Vec::new();
	use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
	PngEncoder::new(&mut png)
		.write_image(&img, w as u32, w as u32, ExtendedColorType::L8)
		.unwrap();
	let mut p = n
		.web("--enroll-client")
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.unwrap();
	p.stdin.take().unwrap().write_all(&png).unwrap();
	let result = p.wait_with_output().unwrap();
	assert!(result.status.success());
	assert_eq!(result.stdout, b"Enrolled\n");
	closed(&l, &server);
	n.hive_ca();
	assert!(l.text("image.toml").contains("one ="));
}
