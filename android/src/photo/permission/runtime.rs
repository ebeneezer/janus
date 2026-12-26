// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CAMERA: &str = "android.permission.CAMERA";

pub(crate) fn register(e: &mut Env, owner: &JObject) -> Result<()> {
	let class = e.get_object_class(owner)?;
	// SAFETY: The generated JanusActivity declares this public native method.
	unsafe {
		let method = NativeMethod::from_raw_parts(
			jni_str!("onRequestPermissionsResult"),
			jni_str!("(I[Ljava/lang/String;[I)V"),
			receive as *mut _,
		);
		e.register_native_methods(class, &[method])
	}
}

pub(super) fn granted(e: &mut Env, owner: &JObject) -> Result<bool> {
	let name = e.new_string(CAMERA)?;
	let args = [Object(&name)];
	Ok(e
		.call_method(
			owner,
			jni_str!("checkSelfPermission"),
			jni_sig!("(Ljava/lang/String;)I"),
			&args,
		)?
		.i()?
		== 0)
}

pub(super) fn start(e: &mut Env, owner: &JObject, id: i32) -> Result<()> {
	if granted(e, owner)? {
		finish(id, true);
		return Ok(());
	}
	let name = e.new_string(CAMERA)?;
	let names = JObjectArray::<JString>::new(e, 1, &name)?;
	let args = [Object(&names), Int(id)];
	e.call_method(
		owner,
		jni_str!("requestPermissions"),
		jni_sig!("([Ljava/lang/String;I)V"),
		&args,
	)?;
	Ok(())
}

extern "system" fn receive(
	mut raw: EnvUnowned,
	owner: JObject,
	id: i32,
	names: JObjectArray<JString>,
	results: JIntArray,
) {
	let answer = raw.with_env(|e| -> Result<bool> {
		let mut code = [-1];
		if names.len(e)? != 1 || results.len(e)? != 1 {
			return Ok(false);
		}
		results.get_region(e, 0, &mut code)?;
		Ok(code[0] == 0 && names.get_element(e, 0)?.try_to_string(e)? == CAMERA && granted(e, &owner)?)
	});
	finish(id, matches!(answer.into_outcome(), jni::Outcome::Ok(true)));
}
