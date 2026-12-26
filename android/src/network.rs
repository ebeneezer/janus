// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep exactly one default network callback for the lifetime of the activity.
use crate::{janus_hive::reconnect, window};
use android_activity::{AndroidApp, MainEvent, PollEvent};
use jni::{Env, JValue::Object, errors::Result, jni_sig, jni_str, objects::JObject, refs::Global};
mod callback;

type Handle = Global<JObject<'static>>;

fn listen(env: &mut Env, owner: &JObject) -> Result<(Handle, Handle)> {
	let service = env.new_string("connectivity")?;
	let manager = env
		.call_method(
			owner,
			jni_str!("getSystemService"),
			jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
			&[Object(&service)],
		)?
		.l()?;
	let manager = env.new_global_ref(manager)?;
	let listener = callback::create(env, owner)?;
	let listener = env.new_global_ref(listener)?;
	env.call_method(
		&manager,
		jni_str!("registerDefaultNetworkCallback"),
		jni_sig!("(Landroid/net/ConnectivityManager$NetworkCallback;)V"),
		&[Object(&listener)],
	)?;
	Ok((manager, listener))
}

pub(super) fn poll(app: &AndroidApp) {
	let watch = window::with_owner(app, listen);
	if watch.is_err() {
		eprintln!("Cannot monitor Android network changes");
	}
	let mut done = false;
	let mut paused = false;
	while !done {
		app.poll_events(None, |event| match event {
			PollEvent::Main(MainEvent::Pause) => paused = true,
			PollEvent::Main(MainEvent::Resume { .. }) if paused => {
				paused = false;
				reconnect();
			}
			PollEvent::Main(MainEvent::Destroy) => done = true,
			_ => {}
		});
	}
	if let Ok((manager, listener)) = watch
		&& window::with_owner(app, |env, _| callback::stop(env, &manager, &listener)).is_err()
	{
		eprintln!("Cannot release Android network callback");
	}
}
