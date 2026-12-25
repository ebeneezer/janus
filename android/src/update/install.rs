// SPDX-License-Identifier: GPL-3.0-or-later
use super::{AndroidApp, Result};
use jni::{
	Env,
	JValue::{Int, Object},
	JavaVM, jni_sig, jni_str,
	objects::JObject,
};
mod package;
mod prompt;
mod publish;

fn activity<T>(app: &AndroidApp, f: impl FnOnce(&mut Env, &JObject) -> Result<T>) -> Result<T> {
	let raw = app.activity_as_ptr().cast();
	// SAFETY: app retains the VM and global Activity throughout this call.
	let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
	vm.attach_current_thread(|env| {
		// SAFETY: do not own or retain the reference after the attached call.
		let owner = unsafe { env.as_cast_raw::<JObject>(&raw)? };
		f(env, &owner)
	})
}

pub(super) fn current(app: &AndroidApp) -> Result<u32> {
	activity(app, |env, owner| package::check(env, owner, None))
}

pub(super) fn offer(app: &AndroidApp, code: u32, bytes: &[u8]) -> Result<()> {
	use std::io::Write;
	let home = app.internal_data_path().ok_or("activity stopped")?;
	let mut file = tempfile::Builder::new().suffix(".apk").tempfile_in(home)?;
	file.write_all(bytes)?;
	let path = file.path().to_str().ok_or("invalid path")?;
	activity(app, |env, owner| {
		if package::check(env, owner, Some(path))? != code {
			return Err("version mismatch".into());
		}
		let uri = publish::save(env, owner, code, bytes)?;
		prompt::show(env, owner, &uri)
	})
}
