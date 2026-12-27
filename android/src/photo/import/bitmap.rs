// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::BoxError;
pub(super) type Image = (usize, usize, Vec<u8>);
mod stream;

pub(super) fn read(app: &AndroidApp, uri: Uri) -> Result<Image, BoxError> {
	let raw = app.activity_as_ptr().cast();
	// SAFETY: The retained app owns these handles until this worker returns.
	let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
	vm.attach_current_thread(|env| {
		// SAFETY: This borrow never escapes the attached thread.
		let owner = unsafe { env.as_cast_raw::<JObject>(&raw)? };
		let result = load(env, &owner, &uri.0);
		if env.exception_check() {
			env.exception_clear();
		}
		result
	})
}

fn load(e: &mut Env, owner: &JObject, uri: &JObject) -> Result<Image, BoxError> {
	let (bytes, size) = stream::read(e, owner, uri)?;
	let opts = e.new_object(jni_str!("android/graphics/BitmapFactory$Options"), jni_sig!("()V"), &[])?;
	let bounds = jni_str!("inJustDecodeBounds");
	e.set_field(&opts, bounds, jni_sig!("Z"), Bool(true))?;
	stream::decode(e, &bytes, size, &opts)?;
	let w = e.get_field(&opts, jni_str!("outWidth"), jni_sig!("I"))?.i()?;
	let h = e.get_field(&opts, jni_str!("outHeight"), jni_sig!("I"))?.i()?;
	if w.min(h) < 100 || w.max(h) > 32768 || i64::from(w) * i64::from(h) > 225_000_000 {
		return Err("unsupported dimensions".into());
	}
	let mut sample = 1;
	while w.max(h) > 2400 * sample {
		sample *= 2
	}
	e.set_field(&opts, bounds, jni_sig!("Z"), Bool(false))?;
	e.set_field(&opts, jni_str!("inSampleSize"), jni_sig!("I"), Int(sample))?;
	let bitmap = stream::decode(e, &bytes, size, &opts)?;
	if bitmap.is_null() {
		return Err("unsupported image".into());
	}
	let data = pixels::luma(e, &bitmap);
	e.call_method(bitmap, jni_str!("recycle"), jni_sig!("()V"), &[])?;
	data
}
