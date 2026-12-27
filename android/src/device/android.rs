// SPDX-License-Identifier: GPL-3.0-or-later
use crate::window::with_owner;
use android_activity::AndroidApp;
use jni::{JValue::Object, jni_sig, jni_str, objects::JString, strings::JNIStr};

pub(super) fn field(app: &AndroidApp, key: &JNIStr) -> Option<String> {
	with_owner(app, |env, _| {
		let value = env
			.get_static_field(jni_str!("android/os/Build"), key, jni_sig!("Ljava/lang/String;"))?
			.l()?;
		env.cast_local::<JString>(value)?.try_to_string(env)
	})
	.ok()
}

pub(super) fn global(app: &AndroidApp) -> Option<String> {
	with_owner(app, |env, owner| {
		let resolver = env
			.call_method(
				owner,
				jni_str!("getContentResolver"),
				jni_sig!("()Landroid/content/ContentResolver;"),
				&[],
			)?
			.l()?;
		let key = env.new_string("device_name")?;
		let value = env
			.call_static_method(
				jni_str!("android/provider/Settings$Global"),
				jni_str!("getString"),
				jni_sig!("(Landroid/content/ContentResolver;Ljava/lang/String;)Ljava/lang/String;"),
				&[Object(&resolver), Object(&key)],
			)?
			.l()?;
		if value.is_null() {
			return Ok(String::new());
		}
		env.cast_local::<JString>(value)?.try_to_string(env)
	})
	.ok()
}
