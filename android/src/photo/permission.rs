// SPDX-License-Identifier: GPL-3.0-or-later
//! Complete the Android permission dialog before the page asks WebView for video.
use android_activity::AndroidApp;
use jni::{
	Env, EnvUnowned,
	JValue::{Int, Object},
	NativeMethod,
	errors::Result,
	jni_sig, jni_str,
	objects::{JClass, JIntArray, JObject, JObjectArray, JString},
};
use std::{
	sync::{
		Mutex,
		atomic::{AtomicU16, Ordering},
	},
	time::Duration,
};
use tokio::sync::oneshot;

mod client;
mod policy;
mod runtime;
mod video;
pub(crate) use client::install;
pub(crate) use runtime::register;

static ACTIVE: Mutex<Option<(i32, oneshot::Sender<bool>)>> = Mutex::new(None);
static NEXT: AtomicU16 = AtomicU16::new(1);

struct Request(i32);

impl Drop for Request {
	fn drop(&mut self) {
		finish(self.0, false);
	}
}

fn finish(id: i32, granted: bool) {
	let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some((_, tx)) = active.take_if(|t| t.0 == id) {
		let _ = tx.send(granted);
	}
}

pub(super) async fn request(app: AndroidApp) -> bool {
	let (tx, rx) = oneshot::channel();
	let id = i32::from(NEXT.fetch_add(1, Ordering::Relaxed));
	{
		let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
		if active.is_some() {
			return false;
		}
		*active = Some((id, tx));
	}
	let guard = Request(id);
	crate::window::post(&app, move |e, owner| {
		if ACTIVE.lock().is_ok_and(|slot| slot.as_ref().is_some_and(|t| t.0 == id))
			&& runtime::start(e, owner, id).is_err()
		{
			e.exception_clear();
			finish(id, false);
		}
		Ok(())
	});
	let ok = matches!(tokio::time::timeout(Duration::from_secs(120), rx).await, Ok(Ok(true)));
	drop(guard);
	ok
}
