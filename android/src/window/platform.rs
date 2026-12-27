// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared JNI access for the activity and its generated callbacks.
use super::*;
use jni::objects::JClass;

pub(crate) fn with_owner<T>(app: &AndroidApp, f: impl FnOnce(&mut Env, &JObject) -> Result<T>) -> Result<T> {
	let raw = app.activity_as_ptr().cast();
	// SAFETY: the retained AndroidApp owns both VM and global Activity references.
	let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
	vm.attach_current_thread(|env| {
		// SAFETY: the borrowed Activity never escapes this attached JNI frame.
		let owner = unsafe { env.as_cast_raw::<JObject>(&raw)? };
		f(env, &owner)
	})
}

pub(crate) fn class<'a>(e: &mut Env<'a>, owner: &JObject, name: &str) -> Result<JClass<'a>> {
	let loader = e
		.call_method(
			owner,
			jni_str!("getClassLoader"),
			jni_sig!("()Ljava/lang/ClassLoader;"),
			&[],
		)?
		.l()?;
	let name = e.new_string(format!("{}.{name}", env!("JANUS_ANDROID_ID")))?;
	let obj = e
		.call_method(
			loader,
			jni_str!("loadClass"),
			jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
			&[Object(&name)],
		)?
		.l()?;
	e.cast_local::<JClass>(obj)
}
