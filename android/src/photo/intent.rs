// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use jni::errors::Result;

pub(super) fn prepare<'a>(e: &mut Env<'a>, owner: &JObject) -> Result<JObject<'a>> {
	provider::register(e, owner)?;
	let uuid = e
		.call_static_method(
			jni_str!("java/util/UUID"),
			jni_str!("randomUUID"),
			jni_sig!("()Ljava/util/UUID;"),
			&[],
		)?
		.l()?;
	let uuid = e
		.call_method(uuid, jni_str!("toString"), jni_sig!("()Ljava/lang/String;"), &[])?
		.l()?;
	let base = e.new_string("content://de.oldfire.janus.preview.capture/")?;
	let url = e
		.call_method(
			base,
			jni_str!("concat"),
			jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"),
			&[Object(&uuid)],
		)?
		.l()?;
	e.call_static_method(
		jni_str!("android/net/Uri"),
		jni_str!("parse"),
		jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
		&[Object(&url)],
	)?
	.l()
}

pub(super) fn launch(e: &mut Env, owner: &JObject, uri: &JObject, id: i32) -> Result<()> {
	let action = e.new_string("android.media.action.IMAGE_CAPTURE")?;
	let intent = e.new_object(
		jni_str!("android/content/Intent"),
		jni_sig!("(Ljava/lang/String;)V"),
		&[Object(&action)],
	)?;
	let field = e.new_string("output")?;
	e.call_method(
		&intent,
		jni_str!("putExtra"),
		jni_sig!("(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;"),
		&[Object(&field), Object(uri)],
	)?;
	// Android copies EXTRA_OUTPUT into ClipData before dispatch.
	e.call_method(
		&intent,
		jni_str!("addFlags"),
		jni_sig!("(I)Landroid/content/Intent;"),
		&[Int(3)],
	)?;
	e.call_method(
		owner,
		jni_str!("startActivityForResult"),
		jni_sig!("(Landroid/content/Intent;I)V"),
		&[Object(&intent), Int(id)],
	)?;
	Ok(())
}
