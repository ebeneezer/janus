// SPDX-License-Identifier: GPL-3.0-or-later
//! The first request carries a random capability outside the URL and browser history.
use super::*;
pub(super) fn page(env: &mut Env, web: &JObject, host: &str, token: &str) -> Result<()> {
	let headers = env.new_object(jni_str!("java/util/HashMap"), jni_sig!("()V"), &[])?;
	let name = env.new_string("X-Janus-Start")?;
	let value = env.new_string(token)?;
	env.call_method(
		&headers,
		jni_str!("put"),
		jni_sig!("(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"),
		&[Object(&name), Object(&value)],
	)?;
	let url = env.new_string(format!("http://{host}/"))?;
	env.call_method(
		web,
		jni_str!("loadUrl"),
		jni_sig!("(Ljava/lang/String;Ljava/util/Map;)V"),
		&[Object(&url), Object(&headers)],
	)?;
	Ok(())
}
