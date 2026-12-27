// SPDX-License-Identifier: GPL-3.0-or-later
use super::decode;
use qrcode::QrCode;

#[path = "frame.rs"]
mod frame;
use frame::scan;

fn ticket() -> String {
	format!("eyJzZXJ2ZXIiOi{}", "cV7_-x0Q".repeat(121))
}

#[test]
fn dense_invitation_at_an_angle() {
	let key = ticket();
	let qr = QrCode::new(&key).unwrap();
	assert_eq!(key.len(), 982);
	for angle in [0., 13., 90., 203., 267.] {
		assert_eq!(scan(&[(&qr, angle)], 5., 170.).as_ref(), Some(&key));
	}
}

#[test]
fn dim_small_codes_with_perspective() {
	let key = frame::sample();
	let qr = QrCode::new(&key).unwrap();
	assert_eq!(qr.width(), 117);
	for angle in [0., 13., 35., 45., 81., 90., 102., 128., 180., 203., 267., 315., 347.] {
		assert_eq!(scan(&[(&qr, angle)], 2.4, 18.).as_ref(), Some(&key), "{angle}°");
	}
	assert_eq!(scan(&[(&qr, 27.)], 3.1, 52.).as_ref(), Some(&key));
}

#[test]
fn rejects_invalid_or_ambiguous_frames() {
	let qr = QrCode::new(ticket()).unwrap();
	let other = QrCode::new("https://example.org").unwrap();
	let invalid = QrCode::new("eyJzZXJ2ZXIiOi+").unwrap();
	assert!(scan(&[(&qr, 0.), (&qr, 0.)], 5., 170.).is_none());
	assert!(scan(&[(&qr, 42.), (&other, 90.)], 3.1, 18.).is_none());
	assert!(scan(&[(&other, 3.)], 5., 170.).is_none());
	assert!(scan(&[(&invalid, 0.)], 5., 170.).is_none());
	assert!(decode(100, 100, vec![255; 10000]).is_none());
	assert!(decode(100, 100, vec![]).is_none());
	assert!(decode(2401, 100, vec![0; 240100]).is_none());
	assert!(decode(usize::MAX, 2, vec![]).is_none());
}

#[path = "screenshot.rs"]
mod screenshot;

#[path = "blur.rs"]
mod blur;
