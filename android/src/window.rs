// SPDX-License-Identifier: GPL-3.0-or-later
//! Android owns the view, touch dispatch and input method.
use android_activity::{AndroidApp, OnCreateState};
use jni::{Env, JValue::Object, JavaVM, errors::Result, jni_sig, jni_str, objects::JObject};

mod load;
mod platform;
pub(crate) use platform::{class, with_owner};
mod view;
pub(crate) use view::post;

#[unsafe(no_mangle)]
fn android_on_create(state: &OnCreateState) {
	let raw = state.activity_as_ptr().cast();
	// SAFETY: both references belong to this synchronous NativeActivity callback.
	let vm = unsafe { JavaVM::from_raw(state.vm_as_ptr().cast()) };
	let r = vm.attach_current_thread(|env| -> Result<()> {
		// SAFETY: the borrowed Activity never escapes onCreate.
		let owner = unsafe { env.as_cast_raw::<JObject>(&raw)? };
		crate::photo::register(env, &owner)?;
		crate::photo::import::register(env, &owner)?;
		let w = env
			.call_method(&owner, jni_str!("getWindow"), jni_sig!("()Landroid/view/Window;"), &[])?
			.l()?;
		let args = [Object(&JObject::null())];
		env.call_method(
			&w,
			jni_str!("takeSurface"),
			jni_sig!("(Landroid/view/SurfaceHolder$Callback2;)V"),
			&args,
		)?;
		env.call_method(
			&w,
			jni_str!("takeInputQueue"),
			jni_sig!("(Landroid/view/InputQueue$Callback;)V"),
			&args,
		)?;
		Ok(())
	});
	if r.is_err() {
		eprintln!("Cannot initialize Android window");
	}
}

pub(super) fn open(app: &AndroidApp, page: crate::session::Page) {
	view::post(app, move |env, owner| view::show(env, owner, page));
}

pub(super) fn failure(app: &AndroidApp) {
	view::post(app, |env: &mut Env, owner| {
		let label = env.new_object(
			jni_str!("android/widget/TextView"),
			jni_sig!("(Landroid/content/Context;)V"),
			&[Object(owner)],
		)?;
		let text = env.new_string("Janus could not start. Check private storage and reopen the app.")?;
		env.call_method(
			&label,
			jni_str!("setText"),
			jni_sig!("(Ljava/lang/CharSequence;)V"),
			&[Object(&text)],
		)?;
		view::mount(env, owner, &label)
	});
}
