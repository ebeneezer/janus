// SPDX-License-Identifier: GPL-3.0-or-later
//! Images and their content URIs never leave the native client.
use android_activity::AndroidApp;
use axum::{Json, Router, routing::post};
use jni::{
	Env, EnvUnowned,
	JValue::{Bool, Int, Object},
	JavaVM, NativeMethod, jni_sig, jni_str,
	objects::JObject,
	refs::Global,
};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::oneshot;

mod bitmap;
mod callback;
mod camera;
mod decode;
mod intent;
mod pixels;
mod provider;
mod ticket;

pub(crate) use callback::register;
type Reply = Result<Option<std::fs::File>, &'static str>;

pub(super) fn attach(web: Router, app: AndroidApp) -> Router {
	web.route(
		"/api/android/invitation",
		post(move || async move {
			static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
			let guard = BUSY.try_lock().map_err(|_| axum::http::StatusCode::CONFLICT)?;
			let result = read(app).await;
			drop(guard);
			Ok::<_, axum::http::StatusCode>(Json(result.unwrap_or_else(|error| json!({"error":error}))))
		}),
	)
}

async fn read(app: AndroidApp) -> Result<Value, &'static str> {
	let Some(image) = camera::capture(&app).await? else {
		return Ok(Value::Null);
	};
	tokio::task::spawn_blocking(move || {
		let (w, h, pixels) = bitmap::read(&app, image).map_err(|_| "Cannot open this photo.")?;
		let key = decode::decode(w, h, pixels).ok_or("Photograph one complete QR code, including its white border.")?;
		ticket::preview(key).map_err(|_| "Invalid Janus invitation.")
	})
	.await
	.map_err(|_| "Photo processing failed.")?
}
