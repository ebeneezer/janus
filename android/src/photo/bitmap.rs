// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::BoxError;
pub(super) type Image = (usize, usize, Vec<u8>);
mod stream;

pub(super) fn read(app: &AndroidApp, file: std::fs::File) -> Result<Image, BoxError> {
	let data = stream::bytes(file)?;
	// SAFETY: The retained app owns these handles until this worker returns.
	let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
	vm.attach_current_thread(|env| {
		let image = env.byte_array_from_slice(&data)?;
		let result = load(env, &image);
		if env.exception_check() {
			env.exception_clear();
		}
		result
	})
}

fn load(e: &mut Env, source: &JObject) -> Result<Image, BoxError> {
	let opts = e.new_object(jni_str!("android/graphics/BitmapFactory$Options"), jni_sig!("()V"), &[])?;
	let bounds = jni_str!("inJustDecodeBounds");
	e.set_field(&opts, bounds, jni_sig!("Z"), Bool(true))?;
	stream::open(e, source, &opts)?;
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
	let bitmap = stream::open(e, source, &opts)?;
	let data = pixels::luma(e, &bitmap);
	e.call_method(bitmap, jni_str!("recycle"), jni_sig!("()V"), &[])?;
	data
}
