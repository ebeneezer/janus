// SPDX-License-Identifier: GPL-3.0-or-later
//! Respond synchronously on the UI thread. Never retain WebView permission requests.
use super::*;

use super::policy::VIDEO;

fn allowed(e: &mut Env, client: &JObject, req: &JObject) -> Result<bool> {
	let origin = e
		.get_field(client, jni_str!("origin"), jni_sig!("Ljava/lang/String;"))?
		.l()?;
	let expected = e.cast_local::<JString>(origin)?.try_to_string(e)?;
	let uri = e
		.call_method(req, jni_str!("getOrigin"), jni_sig!("()Landroid/net/Uri;"), &[])?
		.l()?;
	let url = e
		.call_method(uri, jni_str!("toString"), jni_sig!("()Ljava/lang/String;"), &[])?
		.l()?;
	let actual = e.cast_local::<JString>(url)?.try_to_string(e)?;
	let list = e
		.call_method(req, jni_str!("getResources"), jni_sig!("()[Ljava/lang/String;"), &[])?
		.l()?;
	let resources = e.cast_local::<JObjectArray<JString>>(list)?;
	let owner = e
		.get_field(client, jni_str!("owner"), jni_sig!("Landroid/app/Activity;"))?
		.l()?;
	let count = resources.len(e)?;
	let first = if count == 1 {
		resources.get_element(e, 0)?.try_to_string(e)?
	} else {
		String::new()
	};
	Ok(policy::allows(
		&expected,
		&actual,
		count,
		&first,
		runtime::granted(e, &owner)?,
	))
}

pub(super) extern "system" fn decide(mut raw: EnvUnowned, client: JObject, req: JObject) {
	let _ = raw
		.with_env(|e| -> Result<()> {
			if allowed(e, &client, &req).unwrap_or(false) {
				let name = e.new_string(VIDEO)?;
				let list = JObjectArray::<JString>::new(e, 1, &name)?;
				e.call_method(
					req,
					jni_str!("grant"),
					jni_sig!("([Ljava/lang/String;)V"),
					&[Object(&list)],
				)?;
			} else {
				e.exception_clear();
				e.call_method(req, jni_str!("deny"), jni_sig!("()V"), &[])?;
			}
			Ok(())
		})
		.into_outcome();
}
