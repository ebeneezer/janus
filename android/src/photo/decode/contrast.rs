// SPDX-License-Identifier: GPL-3.0-or-later

/// Expand dim camera frames before HybridBinarizer applies its fixed local
/// contrast threshold. Clip the outer 1% at either end to ignore glare.
pub(super) fn stretch(luma: &mut [u8]) {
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
	for value in luma {
		*value = levels[*value as usize];
	}
}
