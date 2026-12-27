// SPDX-License-Identifier: GPL-3.0-or-later
//! Android 10+ allows the app to add its own verified APK to Downloads.
use super::*;

pub(super) fn save<'a>(env: &mut Env<'a>, owner: &JObject, code: u32, bytes: &[u8]) -> Result<JObject<'a>> {
	let resolver = env
		.call_method(
			owner,
			jni_str!("getContentResolver"),
			jni_sig!("()Landroid/content/ContentResolver;"),
			&[],
		)?
		.l()?;
	let downloads = env
		.get_static_field(
			jni_str!("android/provider/MediaStore$Downloads"),
			jni_str!("EXTERNAL_CONTENT_URI"),
			jni_sig!("Landroid/net/Uri;"),
		)?
		.l()?;
	let values = env.new_object(jni_str!("android/content/ContentValues"), jni_sig!("()V"), &[])?;
	let name = format!("Janus-Android-arm64-v8a-{code}.apk");
	for (key, value) in [("_display_name", name.as_str()), ("mime_type", super::prompt::MIME)] {
		let k = env.new_string(key)?;
		let v = env.new_string(value)?;
		env.call_method(
			&values,
			jni_str!("put"),
			jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
			&[Object(&k), Object(&v)],
		)?;
	}
	let uri = env
		.call_method(
			&resolver,
			jni_str!("insert"),
			jni_sig!("(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;"),
			&[Object(&downloads), Object(&values)],
		)?
		.l()?;
	let stream = env
		.call_method(
			&resolver,
			jni_str!("openOutputStream"),
			jni_sig!("(Landroid/net/Uri;)Ljava/io/OutputStream;"),
			&[Object(&uri)],
		)?
		.l()?;
	let data = env.byte_array_from_slice(bytes)?;
	env.call_method(&stream, jni_str!("write"), jni_sig!("([B)V"), &[Object(&data)])?;
	env.call_method(stream, jni_str!("close"), jni_sig!("()V"), &[])?;
	Ok(uri)
}
