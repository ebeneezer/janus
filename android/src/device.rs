// SPDX-License-Identifier: GPL-3.0-or-later
//! Local title only. Enrollment continues to use the device certificate.

fn label(name: Option<String>, model: impl FnOnce() -> Option<String>) -> String {
	let present = |value: &String| !value.trim().is_empty();
	name
		.filter(present)
		.or_else(|| model().filter(present))
		.map(|s| s.trim().to_owned())
		.unwrap_or_else(|| "Device".into())
}

#[cfg(target_os = "android")]
/// Read Settings.Global.DEVICE_NAME or the model if the setting is empty or unavailable.
pub(super) fn read(app: &android_activity::AndroidApp) -> String {
	use crate::window::with_owner;
	use jni::{JValue::Object, jni_sig, jni_str, objects::JString};

	let name = with_owner(app, |env, owner| {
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
	});
	label(name.ok(), || {
		with_owner(app, |env, _| {
			let model = env
				.get_static_field(
					jni_str!("android/os/Build"),
					jni_str!("MODEL"),
					jni_sig!("Ljava/lang/String;"),
				)?
				.l()?;
			env.cast_local::<JString>(model)?.try_to_string(env)
		})
		.ok()
	})
}

#[cfg(test)]
mod tests;
