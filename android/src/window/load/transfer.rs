// SPDX-License-Identifier: GPL-3.0-or-later
//! Transfer exactly one endpoint, once, to the exact packaged origin.
use super::*;

pub(super) extern "system" fn ready(mut raw: EnvUnowned, client: JObject, web: JObject, url: JString) {
	let result = raw.with_env(|e| -> Result<()> {
		if url.try_to_string(e)? != format!("{ORIGIN}/") {
			return Ok(());
		}
		let key = jni_str!("peer");
		let ty = jni_sig!("Landroid/webkit/WebMessagePort;");
		let peer = e.get_field(&client, key, &ty)?.l()?;
		if peer.is_null() {
			return Ok(());
		}
		e.set_field(&client, key, ty, Object(&JObject::null()))?;
		let name = e.new_string(ORIGIN)?;
		let target = e
			.call_static_method(
				jni_str!("android/net/Uri"),
				jni_str!("parse"),
				jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
				&[Object(&name)],
			)?
			.l()?;
		let ports = e.new_object_array(1, jni_str!("android/webkit/WebMessagePort"), &peer)?;
		let text = e
			.get_field(&client, jni_str!("nonce"), jni_sig!("Ljava/lang/String;"))?
			.l()?;
		let message = e.new_object(
			jni_str!("android/webkit/WebMessage"),
			jni_sig!("(Ljava/lang/String;[Landroid/webkit/WebMessagePort;)V"),
			&[Object(&text), Object(&ports)],
		)?;
		e.call_method(
			&web,
			jni_str!("postWebMessage"),
			jni_sig!("(Landroid/webkit/WebMessage;Landroid/net/Uri;)V"),
			&[Object(&message), Object(&target)],
		)?;
		Ok(())
	});
	if !matches!(result.into_outcome(), jni::Outcome::Ok(())) {
		eprintln!("Cannot open Janus channel")
	}
}
