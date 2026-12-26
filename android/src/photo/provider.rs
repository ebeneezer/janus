// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::os::fd::AsRawFd;

pub(super) fn register(e: &mut Env, owner: &JObject) -> jni::errors::Result<()> {
	let loader = e
		.call_method(
			owner,
			jni_str!("getClassLoader"),
			jni_sig!("()Ljava/lang/ClassLoader;"),
			&[],
		)?
		.l()?;
	let name = e.new_string("de.oldfire.janus.preview.Capture")?;
	let obj = e
		.call_method(
			loader,
			jni_str!("loadClass"),
			jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
			&[Object(&name)],
		)?
		.l()?;
	let class = e.cast_local::<jni::objects::JClass>(obj)?;
	// SAFETY: The generated Capture provider declares this JNI method.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("openFile"),
			jni_str!("(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;"),
			open as *mut _,
		);
		e.register_native_methods(class, &[method])
	}
}

extern "system" fn open(mut raw: EnvUnowned, _: JObject, uri: JObject, _: JObject) -> jni::sys::jobject {
	let r = raw.with_env(|e| -> jni::errors::Result<_> {
		let state = callback::ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
		if let Some(t) = state.as_ref()
			&& e
				.call_method(
					&t.uri,
					jni_str!("equals"),
					jni_sig!("(Ljava/lang/Object;)Z"),
					&[Object(&uri)],
				)?
				.z()?
		{
			let fd = e
				.call_static_method(
					jni_str!("android/os/ParcelFileDescriptor"),
					jni_str!("fromFd"),
					jni_sig!("(I)Landroid/os/ParcelFileDescriptor;"),
					&[Int(t.file.as_raw_fd())],
				)?
				.l()?;
			return Ok(fd.into_raw());
		}
		e.throw_new(
			jni_str!("java/io/FileNotFoundException"),
			jni_str!("Expired camera request"),
		)?;
		Ok(std::ptr::null_mut())
	});
	match r.into_outcome() {
		jni::Outcome::Ok(fd) => fd,
		_ => std::ptr::null_mut(),
	}
}
