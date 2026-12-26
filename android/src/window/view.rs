// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use jni::JValue::Bool;

pub(crate) fn post(app: &AndroidApp, f: impl FnOnce(&mut Env, &JObject) -> Result<()> + Send + 'static) {
	let handle = app.clone();
	app.run_on_java_main_thread(Box::new(move || {
		if with_owner(&handle, f).is_err() {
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

pub(super) fn show(env: &mut Env, owner: &JObject, page: crate::session::Page) -> Result<()> {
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
		(jni_str!("setBlockNetworkLoads"), true),
		(jni_str!("setJavaScriptEnabled"), true),
		(jni_str!("setMediaPlaybackRequiresUserGesture"), false),
	] {
		env.call_method(&cfg, method, jni_sig!("(Z)V"), &[Bool(on)])?;
	}
	crate::photo::install(env, owner, &web)?;
	mount(env, owner, &web)?;
	super::load::page(env, owner, &web, page)
}
