// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::Mutex;

type Target = (i32, oneshot::Sender<Reply>);
static ACTIVE: Mutex<Option<Target>> = Mutex::new(None);

pub(super) fn expect(id: i32, tx: oneshot::Sender<Reply>) {
	*ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, tx));
}

pub(super) fn deliver(id: i32, answer: Reply) {
	let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some((_, tx)) = active.take_if(|t| t.0 == id) {
		let _ = tx.send(answer);
	}
}

pub(crate) fn register(e: &mut Env, owner: &JObject) -> jni::errors::Result<()> {
	let class = e.get_object_class(owner)?;
	// SAFETY: JanusActivity declares this instance native with the exact
	// ABI below. The borrowed class and the static function outlive the call.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("onActivityResult"),
			jni_str!("(IILandroid/content/Intent;)V"),
			receive as *mut _,
		);
		e.register_native_methods(class, &[method])
	}
}

extern "system" fn receive(mut raw: EnvUnowned, _: JObject, id: i32, status: i32, data: JObject) {
	let _ = raw
		.with_env(|env| -> jni::errors::Result<()> {
			if !active(id) {
				return Ok(());
			}
			let result = if status != -1 {
				Ok(None)
			} else if data.is_null() {
				Err("Missing photo.")
			} else {
				let uri = env
					.call_method(&data, jni_str!("getData"), jni_sig!("()Landroid/net/Uri;"), &[])
					.and_then(|v| v.l())
					.and_then(|v| env.new_global_ref(v));
				env.exception_clear();
				uri.map(Uri).map(Some).map_err(|_| "Cannot read photo selection.")
			};
			deliver(id, result);
			Ok(())
		})
		.into_outcome();
}

pub(super) fn active(id: i32) -> bool {
	ACTIVE.lock().is_ok_and(|v| v.as_ref().is_some_and(|t| t.0 == id))
}
