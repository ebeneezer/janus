// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{contrast, detect};
use super::{QrCode, decode, screenshot::draw, ticket};

fn square(key: &str) -> (usize, Vec<u8>) {
	let code = QrCode::new(key).unwrap();
	let side = (code.width() + 8) * 3;
	let mut image = vec![255; side * side];
	draw(&code, &mut image, side, 12, 12, 3);
	(side, image)
}

fn blur(side: usize, mut pixels: Vec<u8>) -> Vec<u8> {
	// Five passes of a separable binomial filter on 3-pixel modules.
	for _ in 0..5 {
		for d in [1, side] {
			let src = pixels.clone();
			for i in d..src.len() - d {
				pixels[i] = ((src[i - d] as u16 + 2 * src[i] as u16 + src[i + d] as u16) / 4) as u8;
			}
		}
	}
	pixels
}

#[test]
fn rescues_only_an_unambiguous_blurred_frame() {
	let key = ticket();
	let (w, sharp) = square(&key);
	let soft = blur(w, sharp.clone());
	let count = |pixels: &[u8]| detect(w, pixels.len() / w, pixels.into()).unwrap().len();
	assert_eq!(count(&soft), 0);
	assert!(decode(w, w, soft.clone()) == Some(key.clone()));
	let pair = soft.repeat(2);
	assert_eq!(count(&pair), 0);
	assert!(decode(w, 2 * w, pair.clone()).is_none());
	let mut enhanced = pair;
	contrast::sharpen(w, &mut enhanced);
	assert_eq!(count(&enhanced), 2);

	// Checkerboard noise hides the invalid code only after sharpening.
	// Retrying either frame would incorrectly leave one valid candidate.
	let mut invalid = square(&format!("{key}+")).1;
	for pixel in invalid.iter_mut().step_by(2) {
		*pixel ^= 40;
	}
	for (mut image, expected) in [(soft, 1), (sharp, 2)] {
		image.extend_from_slice(&invalid);
		assert_eq!(count(&image), expected);
		assert!(decode(w, 2 * w, image.clone()).is_none());
		contrast::sharpen(w, &mut image);
		let enhanced = detect(w, 2 * w, image.into()).unwrap();
		assert!(matches!(enhanced.as_slice(), [code] if code.getText() == key));
	}
}
