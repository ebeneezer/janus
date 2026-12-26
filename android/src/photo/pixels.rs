// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::BoxError;
use jni::objects::JIntArray;

pub(super) fn luma(env: &mut Env, b: &JObject) -> Result<bitmap::Image, BoxError> {
	let w = env.call_method(b, jni_str!("getWidth"), jni_sig!("()I"), &[])?.i()?;
	let h = env.call_method(b, jni_str!("getHeight"), jni_sig!("()I"), &[])?.i()?;
	if w.min(h) < 1 || w.max(h) > 2400 {
		return Err("unsupported bitmap".into());
	}
	let mut pixels = Vec::with_capacity((w * h) as usize);
	let mut block = vec![0i32; (w * 64) as usize];
	let array = JIntArray::new(env, block.len())?;
	for y in (0..h).step_by(64) {
		let count = (h - y).min(64);
		env.call_method(
			b,
			jni_str!("getPixels"),
			jni_sig!("([IIIIIII)V"),
			&[Object(&array), Int(0), Int(w), Int(0), Int(y), Int(w), Int(count)],
		)?;
		let rows = &mut block[..(count * w) as usize];
		array.get_region(env, 0, rows)?;
		pixels.extend(rows.iter().map(|argb| {
			let [_, r, g, b] = argb.to_be_bytes();
			((u16::from(r) + 2 * u16::from(g) + u16::from(b)) / 4) as u8
		}));
	}
	Ok((w as usize, h as usize, pixels))
}
