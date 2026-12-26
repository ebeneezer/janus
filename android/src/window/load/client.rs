// SPDX-License-Identifier: GPL-3.0-or-later
//! WebView.loadDataWithBaseURL is app-initiated. Refuse page-initiated navigation.
use super::*;

extern "system" fn block(_: EnvUnowned, _: JObject, _: JObject, _: JObject) -> jni::sys::jboolean {
	jni::sys::JNI_TRUE
}

pub(super) fn install(e: &mut Env, owner: &JObject, web: &JObject, peer: &JObject, nonce: &str) -> Result<()> {
	let class = class(e, owner, "PageClient")?;
	// SAFETY: The generated PageClient has these native overrides and exact descriptors.
	unsafe {
		let finished = NativeMethod::from_raw_parts(
			jni_str!("onPageFinished"),
			jni_str!("(Landroid/webkit/WebView;Ljava/lang/String;)V"),
			transfer::ready as *mut _,
		);
		let navigate = NativeMethod::from_raw_parts(
			jni_str!("shouldOverrideUrlLoading"),
			jni_str!("(Landroid/webkit/WebView;Landroid/webkit/WebResourceRequest;)Z"),
			block as *mut _,
		);
		e.register_native_methods(&class, &[finished, navigate])?;
	}
	let client = e.new_object(&class, jni_sig!("()V"), &[])?;
	let nonce = e.new_string(nonce)?;
	e.set_field(
		&client,
		jni_str!("nonce"),
		jni_sig!("Ljava/lang/String;"),
		Object(&nonce),
	)?;
	e.set_field(
		&client,
		jni_str!("peer"),
		jni_sig!("Landroid/webkit/WebMessagePort;"),
		Object(peer),
	)?;
	e.call_method(
		web,
		jni_str!("setWebViewClient"),
		jni_sig!("(Landroid/webkit/WebViewClient;)V"),
		&[Object(&client)],
	)?;
	Ok(())
}
