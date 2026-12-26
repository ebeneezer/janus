// SPDX-License-Identifier: GPL-3.0-or-later
//! Local signed content with a secure WebView origin. No socket or host lookup.
use super::*;
use crate::session::{ORIGIN, Page};
use jni::{
	EnvUnowned, NativeMethod,
	objects::{JObjectArray, JString},
};

mod client;
mod message;
mod transfer;

pub(super) fn page(e: &mut Env, owner: &JObject, web: &JObject, page: Page) -> Result<()> {
	let array = e
		.call_method(
			web,
			jni_str!("createWebMessageChannel"),
			jni_sig!("()[Landroid/webkit/WebMessagePort;"),
			&[],
		)?
		.l()?;
	let ports = e.cast_local::<JObjectArray>(array)?;
	let local = ports.get_element(e, 0)?;
	let peer = ports.get_element(e, 1)?;
	let callback = message::listen(e, owner, &local)?;
	client::install(e, owner, web, &peer, &page.nonce)?;
	let html = page.bind(e, &callback, &local)?;
	let html = e.new_string(html)?;
	let url = e.new_string(format!("{ORIGIN}/"))?;
	let mime = e.new_string("text/html")?;
	let encoding = e.new_string("UTF-8")?;
	e.call_method(
		web,
		jni_str!("loadDataWithBaseURL"),
		jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
		&[
			Object(&url),
			Object(&html),
			Object(&mime),
			Object(&encoding),
			Object(&url),
		],
	)?;
	Ok(())
}
