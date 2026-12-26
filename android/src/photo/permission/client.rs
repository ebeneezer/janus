// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(crate) fn install(e: &mut Env, owner: &JObject, web: &JObject, host: &str) -> Result<()> {
	let loader = e
		.call_method(
			owner,
			jni_str!("getClassLoader"),
			jni_sig!("()Ljava/lang/ClassLoader;"),
			&[],
		)?
		.l()?;
	let name = e.new_string("de.oldfire.janus.preview.CameraClient")?;
	let obj = e
		.call_method(
			loader,
			jni_str!("loadClass"),
			jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
			&[Object(&name)],
		)?
		.l()?;
	let class = e.cast_local::<JClass>(obj)?;
	// SAFETY: CameraClient declares this method with the matching JNI descriptor.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("onPermissionRequest"),
			jni_str!("(Landroid/webkit/PermissionRequest;)V"),
			video::decide as *mut _,
		);
		e.register_native_methods(&class, &[method])?;
	}
	let client = e.new_object(&class, jni_sig!("()V"), &[])?;
	let origin = e.new_string(format!("http://{host}"))?;
	e.set_field(
		&client,
		jni_str!("origin"),
		jni_sig!("Ljava/lang/String;"),
		Object(&origin),
	)?;
	e.set_field(
		&client,
		jni_str!("owner"),
		jni_sig!("Landroid/app/Activity;"),
		Object(owner),
	)?;
	e.call_method(
		web,
		jni_str!("setWebChromeClient"),
		jni_sig!("(Landroid/webkit/WebChromeClient;)V"),
		&[Object(&client)],
	)?;
	Ok(())
}
