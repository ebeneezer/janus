// SPDX-License-Identifier: GPL-3.0-or-later
//! Check and stage automatically. Only an explicit tap may launch the installer.
use crate::{BoxError, ota};
use android_activity::AndroidApp;
use axum::{Json, Router, body::Bytes, http::StatusCode, routing::get};
use std::{sync::Arc, time::Duration};
use tokio::sync::Mutex;

mod feed;
mod install;
mod stage;
type Result<T> = std::result::Result<T, BoxError>;
type Staged = Option<(String, u32, Bytes)>;

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
	Auto,
	Check,
	Install(u32),
}

pub(super) fn attach(router: Router, app: AndroidApp) -> Router {
	let current = app.clone();
	let build = get(move || async move {
		install::current(&current)
			.map(Json)
			.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
	});
	let cache = Arc::new(Mutex::new(None));
	router.route(
		"/api/android/update",
		build.post(move |Json(action): Json<Action>| async move {
			let mut lock = cache.try_lock().map_err(|_| StatusCode::CONFLICT)?;
			let current = install::current(&app).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
			let Action::Install(requested) = action else {
				let check = stage::check(current, matches!(action, Action::Check), &mut lock);
				return match tokio::time::timeout(Duration::from_secs(75), check).await {
					Ok(Ok(version)) => Ok(Json(version)),
					_ => Err(StatusCode::BAD_GATEWAY),
				};
			};
			let Some((_, code, apk)) = lock.clone() else {
				return Err(StatusCode::CONFLICT);
			};
			if requested != code || code <= current {
				return Err(StatusCode::CONFLICT);
			}
			match tokio::task::spawn_blocking(move || install::offer(&app, code, &apk)).await {
				Ok(Ok(())) => Ok(Json(code)),
				_ => Err(StatusCode::INTERNAL_SERVER_ERROR),
			}
		}),
	)
}
