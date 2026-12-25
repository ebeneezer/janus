// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) const MIME: &str = "application/vnd.android.package-archive";

pub(super) fn show(env: &mut Env, owner: &JObject, uri: &JObject) -> Result<()> {
	let action = env.new_string("android.intent.action.VIEW")?;
	let intent = env.new_object(
		jni_str!("android/content/Intent"),
		jni_sig!("(Ljava/lang/String;)V"),
		&[Object(&action)],
	)?;
	let mime = env.new_string(MIME)?;
	env.call_method(
		&intent,
		jni_str!("setDataAndType"),
		jni_sig!("(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;"),
		&[Object(uri), Object(&mime)],
	)?;
	// FLAG_GRANT_READ_URI_PERMISSION
	env.call_method(
		&intent,
		jni_str!("addFlags"),
		jni_sig!("(I)Landroid/content/Intent;"),
		&[Int(1)],
	)?;
	env.call_method(
		owner,
		jni_str!("startActivity"),
		jni_sig!("(Landroid/content/Intent;)V"),
		&[Object(&intent)],
	)?;
	Ok(())
}
