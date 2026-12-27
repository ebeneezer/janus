// SPDX-License-Identifier: GPL-3.0-or-later
use std::borrow::Cow;

/// Expand dim camera frames before HybridBinarizer applies its fixed local
/// contrast threshold. Clip the outer 1% at either end to ignore glare.
pub(super) fn stretch(luma: &mut Cow<'_, [u8]>) {
	let mut histogram = [0usize; 256];
	for &value in luma.iter() {
		histogram[value as usize] += 1;
	}
	let mut count = 0;
	for n in &mut histogram {
		count += *n;
		*n = count;
	}
	let tail = luma.len() / 100;
	let low = histogram.partition_point(|&n| n <= tail);
	let high = histogram.partition_point(|&n| n < luma.len() - tail);
	// Leave mostly uniform frames intact. A distant code may occupy less than 1%.
	if low >= high || (low, high) == (0, 255) {
		return;
	}
	let mut levels = [0u8; 256];
	for (i, value) in levels.iter_mut().enumerate() {
		*value = ((i.clamp(low, high) - low) * 255 / (high - low)) as u8;
	}
	for value in luma.to_mut() {
		*value = levels[*value as usize];
	}
}

/// Sharpen the original pixels in place, preserving the border and one source row.
pub(super) fn sharpen(width: usize, luma: &mut [u8]) {
	let mut previous = luma[..width].to_vec();
	for row in (width..luma.len() - width).step_by(width) {
		let mut left = luma[row];
		for (x, above) in previous.iter_mut().enumerate().take(width - 1).skip(1) {
			let i = row + x;
			let center = luma[i];
			let horizontal = left as i16 + luma[i + 1] as i16;
			let vertical = *above as i16 + luma[i + width] as i16;
			luma[i] = (5 * center as i16 - horizontal - vertical).clamp(0, 255) as u8;
			*above = center;
			left = center;
		}
	}
}
