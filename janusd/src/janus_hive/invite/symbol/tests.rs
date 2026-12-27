// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Color, QrCode, page};

#[test]
fn svg_reproduces_every_module_without_exposing_plaintext() {
	let ticket = "Janus-fixture_12".repeat(75);
	let html = page(ticket.as_bytes(), 37).unwrap();
	assert!(!html.contains(&ticket));
	assert!(!html.contains("<script"));
	assert!(html.contains(r#"http-equiv="refresh" content="4""#));
	assert!(html.contains("animation:expire 0s 6s forwards"));
	let qr = QrCode::new(&ticket).unwrap();
	let width = qr.width();
	let side = width + 10;
	assert!(html.contains(&format!(r#"viewBox="-5 -5 {side} {side}""#)));

	let path = html
		.split_once(" d=\"")
		.unwrap()
		.1
		.strip_suffix("\"/></svg></body></html>")
		.unwrap();
	let mut pixels = vec![Color::Light; width * width];
	for run in path.split('M').skip(1) {
		let (start, rest) = run.split_once(' ').unwrap();
		let (row, rest) = rest.split_once('h').unwrap();
		let (length, end) = rest.split_once("v1H").unwrap();
		assert_eq!(end, format!("{start}z"));
		let x = start.parse::<usize>().unwrap();
		let y = row.parse::<usize>().unwrap();
		let count = length.parse::<usize>().unwrap();
		assert!(x + count <= width);
		let first = y * width + x;
		pixels[first..first + count].fill(Color::Dark);
	}
	assert_eq!(pixels, qr.into_colors());
}

#[test]
fn refresh_at_expiry_and_reject_invalid_invitations() {
	assert!(
		page(b"ticket", 2)
			.unwrap()
			.contains(r#"http-equiv="refresh" content="2""#)
	);
	assert!(page(b"ticket", 2).unwrap().contains("animation:expire 0s 2s forwards"));
	assert!(page(&[b'x'; 2400], 3).is_some());
	assert!(page(b"ticket", 0).is_none());
	assert!(page(b"", 3).is_none());
	assert!(page(&[b'x'; 3000], 3).is_none());
}
