// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::atomic::{AtomicU16, Ordering};

struct Pending(i32);
impl Drop for Pending {
	fn drop(&mut self) {
		callback::deliver(self.0, Ok(None));
	}
}

pub(super) async fn choose(app: &AndroidApp) -> Reply {
	static NEXT: AtomicU16 = AtomicU16::new(1);
	let id = i32::from(NEXT.fetch_add(1, Ordering::Relaxed));
	let (tx, rx) = oneshot::channel();
	callback::expect(id, tx);
	let guard = Pending(id);
	crate::window::post(app, move |env, owner| {
		if !callback::active(id) {
			return Ok(());
		}
		if launch(env, owner, id).is_err() {
			env.exception_clear();
			callback::deliver(id, Err("Cannot open the photo picker."));
		}
		Ok(())
	});
	let answer = tokio::time::timeout(Duration::from_secs(300), rx)
		.await
		.map_err(|_| "Photo selection timed out.")?
		.map_err(|_| "Photo selection interrupted.")?;
	drop(guard);
	answer
}

fn launch(e: &mut Env, owner: &JObject, id: i32) -> jni::errors::Result<()> {
	let sdk = e
		.get_static_field(jni_str!("android/os/Build$VERSION"), jni_str!("SDK_INT"), jni_sig!("I"))?
		.i()?;
	if sdk >= 33 && open(e, owner, id, "android.provider.action.PICK_IMAGES").is_ok() {
		return Ok(());
	}
	if e.exception_check() {
		e.exception_clear();
	}
	open(e, owner, id, "android.intent.action.OPEN_DOCUMENT")
}
fn open(e: &mut Env, owner: &JObject, id: i32, action: &str) -> jni::errors::Result<()> {
	let action = e.new_string(action)?;
	let intent = e.new_object(
		jni_str!("android/content/Intent"),
		jni_sig!("(Ljava/lang/String;)V"),
		&[Object(&action)],
	)?;
	let mime = e.new_string("image/*")?;
	e.call_method(
		&intent,
		jni_str!("setType"),
		jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
		&[Object(&mime)],
	)?;
	e.call_method(
		owner,
		jni_str!("startActivityForResult"),
		jni_sig!("(Landroid/content/Intent;I)V"),
		&[Object(&intent), Int(id)],
	)?;
	Ok(())
}
