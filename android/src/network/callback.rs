// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use jni::{EnvUnowned, NativeMethod};

// Since API 26 this follows every onAvailable and also reports route and DNS changes.
extern "system" fn changed(_: EnvUnowned, _: JObject, _: JObject, _: JObject) {
	reconnect();
}

extern "system" fn lost(_: EnvUnowned, _: JObject, _: JObject) {
	reconnect();
}

pub(super) fn create<'a>(env: &mut Env<'a>, owner: &JObject) -> Result<JObject<'a>> {
	let class = window::class(env, owner, "NetworkListener")?;
	// SAFETY: the generated NetworkListener declares both native overrides with these descriptors.
	unsafe {
		let link = NativeMethod::from_raw_parts(
			jni_str!("onLinkPropertiesChanged"),
			jni_str!("(Landroid/net/Network;Landroid/net/LinkProperties;)V"),
			changed as *mut _,
		);
		let loss = NativeMethod::from_raw_parts(jni_str!("onLost"), jni_str!("(Landroid/net/Network;)V"), lost as *mut _);
		env.register_native_methods(&class, &[link, loss])?;
	}
	env.new_object(&class, jni_sig!("()V"), &[])
}

pub(super) fn stop(env: &mut Env, manager: &JObject, listener: &JObject) -> Result<()> {
	env.call_method(
		manager,
		jni_str!("unregisterNetworkCallback"),
		jni_sig!("(Landroid/net/ConnectivityManager$NetworkCallback;)V"),
		&[Object(listener)],
	)?;
	Ok(())
}
