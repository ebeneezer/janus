// SPDX-License-Identifier: GPL-3.0-or-later
use rxing::{
	BarcodeFormat, BinaryBitmap, DecodeHints, Luma8Source, common::HybridBinarizer, multi::MultipleBarcodeReader,
	qrcode::cpp_port::QrReader,
};

/// Return the sole invitation candidate in a packed grayscale photo.
/// The caller still validates the ticket and issuer details.
pub(crate) fn decode(width: usize, height: usize, luma: Vec<u8>) -> Option<String> {
	// The hybrid threshold uses a 5 × 5 neighborhood of 8-pixel blocks.
	if width.min(height) < 40 || width.max(height) > 2400 {
		return None;
	}
	let source = Luma8Source::new(luma, width as u32, height as u32).ok()?;
	let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
	let hints = DecodeHints {
		PossibleFormats: Some([BarcodeFormat::QR_CODE].into()),
		TryHarder: Some(true),
		..Default::default()
	};
	let results = QrReader.decode_multiple_with_hints(&mut image, &hints).ok()?;
	let [code] = results.as_slice() else { return None };
	let text = code.getText();
	// The issuer always serializes {"server": first. Full parsing follows.
	let body = text.strip_prefix("eyJzZXJ2ZXIiOi")?;
	(!body.is_empty()
		&& body
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
	.then(|| text.to_owned())
}

#[cfg(test)]
#[path = "decode/tests.rs"]
mod tests;
