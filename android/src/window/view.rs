// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use jni::JValue::Bool;

pub(crate) fn post(app: &AndroidApp, f: impl FnOnce(&mut Env, &JObject) -> Result<()> + Send + 'static) {
	let handle = app.clone();
	app.run_on_java_main_thread(Box::new(move || {
		let raw = handle.activity_as_ptr().cast();
		// SAFETY: this callback runs on the VM thread of the retained AndroidApp.
		let vm = unsafe { JavaVM::from_raw(handle.vm_as_ptr().cast()) };
		let result = vm.attach_current_thread(|env| -> Result<()> {
			// SAFETY: the global Activity is borrowed during the callback only.
			let owner = unsafe { env.as_cast_raw::<JObject>(&raw)? };
			f(env, &owner)
		});
		if result.is_err() {
			eprintln!("Cannot display Janus");
		}
	}));
}

pub(super) fn mount(env: &mut Env, owner: &JObject, view: &JObject) -> Result<()> {
	env.call_method(
		owner,
		jni_str!("setContentView"),
		jni_sig!("(Landroid/view/View;)V"),
		&[Object(view)],
	)?;
	Ok(())
}

pub(super) fn show(env: &mut Env, owner: &JObject, host: &str, token: &str) -> Result<()> {
	let web = env.new_object(
		jni_str!("android/webkit/WebView"),
		jni_sig!("(Landroid/content/Context;)V"),
		&[Object(owner)],
	)?;
	let cfg = env
		.call_method(
			&web,
			jni_str!("getSettings"),
			jni_sig!("()Landroid/webkit/WebSettings;"),
			&[],
		)?
		.l()?;
	for (method, on) in [
		(jni_str!("setAllowFileAccess"), false),
		(jni_str!("setAllowContentAccess"), false),
		(jni_str!("setJavaScriptEnabled"), true),
		(jni_str!("setMediaPlaybackRequiresUserGesture"), false),
	] {
		env.call_method(&cfg, method, jni_sig!("(Z)V"), &[Bool(on)])?;
	}
	crate::photo::install(env, owner, &web, host)?;
	mount(env, owner, &web)?;
	super::load::page(env, &web, host, token)
}
