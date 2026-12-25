// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Active, Hub, Task, Value, json, now};
use axum::{
	Json, Router,
	extract::State,
	http::StatusCode as Code,
	routing::{get, post},
};
use std::sync::atomic::Ordering::Relaxed;

type Control = (Hub, Active);
pub(crate) fn attach(app: Router, h: Hub, stats: janusd::janus_telemetry::Telemetry) -> Router {
	let live = Active::default();
	let state = (h.clone(), live.clone());
	tokio::spawn(async move {
		let mut known = std::collections::BTreeSet::new();
		let mut rx = h.revision.subscribe();
		loop {
			for name in h.names() {
				if known.insert(name.clone())
					&& let Some(link) = h.runner(&name)
				{
					tokio::spawn(super::queue::listen(name, link, live.clone(), stats.clone()));
				}
			}
			if rx.changed().await.is_err() {
				break;
			}
		}
	});
	app.merge(
		Router::new()
			.route("/api/client/runs", get(snapshot).post(arm))
			.route("/api/client/stop", post(stop))
			.with_state(state),
	)
}
async fn snapshot(State((_, live)): State<Control>) -> Json<Value> {
	let rows: serde_json::Map<_, _> = live
		.lock()
		.unwrap()
		.iter()
		.map(|(k, m)| (k.clone(), m.sample()))
		.collect();
	Json(Value::Object(rows))
}
async fn stop(State((_, live)): State<Control>, Json(t): Json<Task>) -> Result<Code, Code> {
	let map = live.lock().unwrap();
	let m = map.get(&t.key()).ok_or(Code::CONFLICT)?;
	m.stop.store(true, Relaxed);
	Ok(Code::NO_CONTENT)
}
async fn arm(State((h, _)): State<Control>, Json(t): Json<Task>) -> Result<Code, Code> {
	let (p, wake) = h.runner(&t.server).ok_or(Code::NOT_FOUND)?;
	if !matches!(t.kind.as_str(), "restore" | "backup")
		|| t.disabled
		|| matches!(t.run["state"].as_str(), Some("running" | "waiting"))
	{
		return Err(Code::CONFLICT);
	}
	let at = t.start_ms.unwrap_or(0).max(now());
	let r = json!({"state":"waiting","due":at,"anchor":at});
	if !t.change(&p, r).await.map_err(|_| Code::BAD_GATEWAY)? {
		return Err(Code::CONFLICT);
	}
	wake.notify_one();
	Ok(Code::NO_CONTENT)
}
