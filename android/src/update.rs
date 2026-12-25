// SPDX-License-Identifier: GPL-3.0-or-later
//! Verify the preview before handing it to Android. No daemon restart or Linux installer.
use crate::{BoxError, ota};
use android_activity::AndroidApp;
use axum::{Json, Router, http::StatusCode, routing::post};
use std::time::Duration;

mod feed;
mod install;
type Result<T> = std::result::Result<T, BoxError>;

pub(super) fn attach(router: Router, app: AndroidApp) -> Router {
	router.route(
		"/api/android/update",
		post(move || async move {
			static CHECK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
			let lock = CHECK.try_lock().map_err(|_| StatusCode::CONFLICT)?;
			let result = tokio::time::timeout(Duration::from_secs(75), check(app)).await;
			drop(lock);
			match result {
				Ok(Ok(message)) => Ok(Json(serde_json::json!({"message":message}))),
				_ => Err(StatusCode::BAD_GATEWAY),
			}
		}),
	)
}

async fn check(app: AndroidApp) -> Result<&'static str> {
	let Some(data) = feed::download().await? else {
		return Ok("No Android preview has been published for this release.");
	};
	let current = install::current(&app)?;
	let key = include_bytes!(env!("JANUS_ANDROID_PUBLIC_KEY"));
	let (code, apk) = ota::verify(&data, key, 0).ok_or("invalid Janus update")?;
	if code <= current {
		return Ok("No newer Android preview is available.");
	}
	let apk = data.slice(data.len() - apk.len()..);
	tokio::task::spawn_blocking(move || install::offer(&app, code, &apk)).await??;
	Ok("Verified update sent to Android. Confirm installation when prompted.")
}
