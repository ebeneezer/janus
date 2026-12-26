// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::Mutex;

pub(super) struct Target {
	pub id: i32,
	pub tx: oneshot::Sender<Reply>,
	pub uri: Global<JObject<'static>>,
	pub file: std::fs::File,
}

pub(super) static ACTIVE: Mutex<Option<Target>> = Mutex::new(None);

pub(super) fn finish(id: i32, status: Result<bool, &'static str>) {
	let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
	if let Some(t) = active.take_if(|t| t.id == id) {
		let _ = t.tx.send(status.map(|ok| ok.then_some(t.file)));
	}
}

pub(crate) fn register(e: &mut Env, owner: &JObject) -> jni::errors::Result<()> {
	let class = e.get_object_class(owner)?;
	// SAFETY: The generated NativeActivity declares the same JNI signature.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("onActivityResult"),
			jni_str!("(IILandroid/content/Intent;)V"),
			receive as *mut _,
		);
		e.register_native_methods(class, &[method])
	}
}

// EXTRA_OUTPUT delivers the full image separately. The result Intent may be null.
extern "system" fn receive(mut raw: EnvUnowned, _: JObject, id: i32, status: i32, _: JObject) {
	let _ = raw
		.with_env(|_| -> jni::errors::Result<()> {
			finish(id, Ok(status == -1));
			Ok(())
		})
		.into_outcome();
}
