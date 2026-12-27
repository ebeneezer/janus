// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn resolver<'a>(env: &mut Env<'a>, owner: &JObject, uri: &JObject) -> Result<JObject<'a>, BoxError> {
	let scheme = env
		.call_method(uri, jni_str!("getScheme"), jni_sig!("()Ljava/lang/String;"), &[])?
		.l()?;
	let content = env.new_string("content")?;
	if !env
		.call_method(
			content,
			jni_str!("equals"),
			jni_sig!("(Ljava/lang/Object;)Z"),
			&[Object(&scheme)],
		)?
		.z()?
	{
		return Err("expected content URI".into());
	}
	Ok(env
		.call_method(
			owner,
			jni_str!("getContentResolver"),
			jni_sig!("()Landroid/content/ContentResolver;"),
			&[],
		)?
		.l()?)
}

use jni::objects::JByteArray;
mod buffer;

pub(super) fn read<'a>(e: &mut Env<'a>, owner: &JObject, uri: &JObject) -> Result<(JByteArray<'a>, i32), BoxError> {
	let resolver = resolver(e, owner, uri)?;
	let input = e
		.call_method(
			resolver,
			jni_str!("openInputStream"),
			jni_sig!("(Landroid/net/Uri;)Ljava/io/InputStream;"),
			&[Object(uri)],
		)?
		.l()?;
	if input.is_null() {
		return Err("no image".into());
	}
	let result = buffer::read(e, &input);
	if e.exception_check() {
		e.exception_clear();
	}
	e.call_method(input, jni_str!("close"), jni_sig!("()V"), &[])?;
	result
}

pub(super) fn decode<'a>(
	e: &mut Env<'a>,
	bytes: &JByteArray,
	size: i32,
	opts: &JObject,
) -> Result<JObject<'a>, BoxError> {
	Ok(e
		.call_static_method(
			jni_str!("android/graphics/BitmapFactory"),
			jni_str!("decodeByteArray"),
			jni_sig!("([BIILandroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;"),
			&[Object(bytes), Int(0), Int(size), Object(opts)],
		)?
		.l()?)
}
