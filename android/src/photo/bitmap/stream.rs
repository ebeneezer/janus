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

// Reopen for the second pass since a provider may expose a non-seekable pipe.
pub(super) fn open<'a>(
	e: &mut Env<'a>,
	resolver: &JObject,
	uri: &JObject,
	opts: &JObject,
) -> Result<JObject<'a>, BoxError> {
	let stream = e
		.call_method(
			resolver,
			jni_str!("openInputStream"),
			jni_sig!("(Landroid/net/Uri;)Ljava/io/InputStream;"),
			&[Object(uri)],
		)?
		.l()?;
	if stream.is_null() {
		return Err("unavailable content".into());
	}
	let result = e.call_static_method(
		jni_str!("android/graphics/BitmapFactory"),
		jni_str!("decodeStream"),
		jni_sig!(
			"(Ljava/io/InputStream;Landroid/graphics/Rect;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;"
		),
		&[Object(&stream), Object(&JObject::null()), Object(opts)],
	);
	if e.exception_check() {
		e.exception_clear();
	}
	e.call_method(stream, jni_str!("close"), jni_sig!("()V"), &[])?;
	Ok(result?.l()?)
}
