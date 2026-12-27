// SPDX-License-Identifier: GPL-3.0-or-later
use rxing::{
	BarcodeFormat, BinaryBitmap, DecodeHints, Luma8Source, RXingResult, common::HybridBinarizer,
	multi::MultipleBarcodeReader, qrcode::cpp_port::QrReader,
};
use std::borrow::Cow;

#[path = "decode/contrast.rs"]
mod contrast;

/// Return the sole invitation candidate. The caller validates the ticket and issuer.
pub(crate) fn decode(width: usize, height: usize, mut luma: Vec<u8>) -> Option<String> {
	// The hybrid threshold uses a 5 × 5 neighborhood of 8-pixel blocks.
	if width.min(height) < 40 || width.max(height) > 2400 || luma.len() != width * height {
		return None;
	}
	let mut results = detect(width, height, Cow::Borrowed(&luma))?;
	if results.is_empty() {
		contrast::sharpen(width, &mut luma);
		results = detect(width, height, Cow::Owned(luma))?;
	}
	// Reject ambiguity before checking the format, even for identical codes.
	let [code] = results.as_slice() else { return None };
	let bytes = code.getRawBytes();
	if bytes.starts_with(b"JQR1") {
		return super::compact::unpack(bytes);
	}
	let text = code.getText();
	let body = text.strip_prefix("eyJzZXJ2ZXIiOi")?;
	(!body.is_empty()
		&& body
			.bytes()
			.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
	.then(|| text.to_owned())
}

fn detect(width: usize, height: usize, mut luma: Cow<'_, [u8]>) -> Option<Vec<RXingResult>> {
	contrast::stretch(&mut luma);
	let source = Luma8Source::new_with_slice(&luma, width as u32, height as u32).ok()?;
	let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
	let hints = DecodeHints {
		PossibleFormats: Some([BarcodeFormat::QR_CODE].into()),
		TryHarder: Some(true),
		..Default::default()
	};
	QrReader.decode_multiple_with_hints(&mut image, &hints).ok()
}

#[cfg(test)]
#[path = "decode/tests.rs"]
mod tests;
