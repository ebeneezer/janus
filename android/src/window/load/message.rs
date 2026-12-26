// SPDX-License-Identifier: GPL-3.0-or-later
//! Only the provided port exposes the client API. No JavaScript interface.
use super::*;

extern "system" fn read(mut raw: EnvUnowned, callback: JObject, _: JObject, message: JObject) {
	let _ = raw
		.with_env(|e| -> Result<()> {
			let data = e
				.call_method(message, jni_str!("getData"), jni_sig!("()Ljava/lang/String;"), &[])?
				.l()?;
			if data.is_null() {
				return Ok(());
			}
			let text = e.cast_local::<JString>(data)?.try_to_string(e)?;
			crate::session::receive(e, &callback, text)
		})
		.into_outcome();
}

pub(super) fn listen<'a>(e: &mut Env<'a>, owner: &JObject, port: &JObject) -> Result<JObject<'a>> {
	let class = class(e, owner, "MessageClient")?;
	// SAFETY: Generated MessageClient declares onMessage with both WebKit arguments.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("onMessage"),
			jni_str!("(Landroid/webkit/WebMessagePort;Landroid/webkit/WebMessage;)V"),
			read as *mut _,
		);
		e.register_native_methods(&class, &[method])?;
	}
	let callback = e.new_object(&class, jni_sig!("()V"), &[])?;
	e.call_method(
		port,
		jni_str!("setWebMessageCallback"),
		jni_sig!("(Landroid/webkit/WebMessagePort$WebMessageCallback;)V"),
		&[Object(&callback)],
	)?;
	Ok(callback)
}
