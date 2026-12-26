// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn bytes(file: std::fs::File) -> Result<Vec<u8>, BoxError> {
	use std::os::unix::fs::FileExt;
	let len = file.metadata()?.len();
	if !(1..=32 * 1024 * 1024).contains(&len) {
		return Err("Empty or oversized camera image".into());
	}
	let mut buf = vec![0; len as usize];
	file.read_exact_at(&mut buf, 0)?;
	Ok(buf)
}

pub(super) fn open<'a>(e: &mut Env<'a>, image: &JObject, opts: &JObject) -> Result<JObject<'a>, BoxError> {
	let len = e
		.call_static_method(
			jni_str!("java/lang/reflect/Array"),
			jni_str!("getLength"),
			jni_sig!("(Ljava/lang/Object;)I"),
			&[Object(image)],
		)?
		.i()?;
	Ok(e
		.call_static_method(
			jni_str!("android/graphics/BitmapFactory"),
			jni_str!("decodeByteArray"),
			jni_sig!("([BIILandroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;"),
			&[Object(image), Int(0), Int(len), Object(opts)],
		)?
		.l()?)
}
