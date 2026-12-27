// SPDX-License-Identifier: GPL-3.0-or-later
use qrcode::{Color, QrCode};

/// Compare every dark cell with the installer ticket without printing either on failure.
pub(in super::super) fn matches_ticket(svg: &str, key: &str) {
	assert!(!svg.contains(key));
	let qr = QrCode::new(key).unwrap();
	let width = qr.width();
	let expected = qr
		.into_colors()
		.into_iter()
		.enumerate()
		.filter_map(|(i, color)| (color == Color::Dark).then_some(i));
	let path = svg.split_once(" d=\"").unwrap().1.split_once('"').unwrap().0;
	let cells = path.split('M').skip(1).flat_map(|run| {
		let (x, rest) = run.split_once(' ').unwrap();
		let (y, rest) = rest.split_once('h').unwrap();
		let (n, end) = rest.split_once("v1H").unwrap();
		assert!(end == format!("{x}z"));
		let first = y.parse::<usize>().unwrap() * width + x.parse::<usize>().unwrap();
		first..first + n.parse::<usize>().unwrap()
	});
	assert!(cells.eq(expected));
}
