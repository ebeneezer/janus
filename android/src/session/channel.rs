// SPDX-License-Identifier: GPL-3.0-or-later
//! Accept messages only from the callback of the currently attached channel.
use super::*;
use crate::window;
use android_activity::AndroidApp;
use jni::{Env, errors::Result, objects::JObject, refs::Global};
use std::sync::Mutex;

mod pump;
type Handle = Global<JObject<'static>>;
type Sender = mpsc::Sender<String>;
static ACTIVE: Mutex<Option<(Handle, Sender)>> = Mutex::new(None);

pub(crate) struct Page {
	app: AndroidApp,
	runtime: tokio::runtime::Handle,
	web: Router,
	html: String,
	pub(crate) nonce: String,
}

pub(crate) fn start(app: &AndroidApp, web: Router) -> std::result::Result<(), crate::BoxError> {
	let (html, nonce) = document::render(
		include_str!(concat!(env!("OUT_DIR"), "/index")),
		include_bytes!(concat!(env!("OUT_DIR"), "/icon")),
	)
	.ok_or("missing UI")?;
	window::open(
		app,
		Page {
			app: app.clone(),
			runtime: tokio::runtime::Handle::current(),
			web,
			html,
			nonce,
		},
	);
	Ok(())
}

impl Page {
	pub(crate) fn bind(self, e: &mut Env, callback: &JObject, port: &JObject) -> Result<String> {
		let port = e.new_global_ref(port)?;
		let callback = e.new_global_ref(callback)?;
		let (tx, calls) = mpsc::channel(128);
		let (replies, rx) = mpsc::channel(8);
		*ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = Some((callback, tx));
		self.runtime.spawn(serve(self.web, calls, replies));
		self.runtime.spawn(pump::run(self.app, pump::Port(port), rx));
		Ok(self.html)
	}
}

pub(crate) fn stop() {
	ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).take();
}

pub(crate) fn receive(e: &Env, callback: &JObject, data: String) -> Result<()> {
	let lock = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some((current, tx)) = lock.as_ref()
		&& e.is_same_object(current, callback)?
		&& data.len() <= 5 * 1024 * 1024
		&& tx.try_send(data).is_err()
	{
		eprintln!("Janus channel busy");
	}
	Ok(())
}
