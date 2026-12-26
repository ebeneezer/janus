// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, Layout, Row, State, Value};
use axum::extract::Query;
use serde::Deserialize;
#[cfg(any(target_os = "android", target_os = "ios", test))]
mod device;

pub(super) async fn load(h: &Hub) -> Result<Option<Row>, Code> {
	let value = h.query(&h.primary(), Call::Preferences).await?;
	serde_json::from_value(value.0).map_err(|_| Code::BAD_GATEWAY)
}
pub(super) async fn workspace(State(h): State<Hub>) -> Result<Json<Option<Layout>>, Code> {
	#[cfg(any(target_os = "android", target_os = "ios"))]
	if let Some(view) = device::local()? {
		return Ok(Json(Some(view)));
	}
	if h.names().is_empty() {
		return Ok(Json(None));
	}
	let saved = load(&h).await?.map(|r| r.layout);
	#[cfg(any(target_os = "android", target_os = "ios"))]
	if let Some(view) = &saved {
		device::save(view, true)?;
	}
	Ok(Json(saved))
}
pub(super) async fn save(State(h): State<Hub>, Json(layout): Json<Layout>) -> Result<Code, Code> {
	if !layout.valid() {
		return Err(Code::BAD_REQUEST);
	}

	#[cfg(any(target_os = "android", target_os = "ios"))]
	{
		device::save(&layout, false)?;
		if h.names().is_empty() {
			return Ok(Code::NO_CONTENT);
		}
	}
	let base = load(&h).await?.map_or(0, |v| v.revision);
	let _ = h.query(&h.primary(), Call::Update { layout, base }).await?;
	Ok(Code::NO_CONTENT)
}
#[derive(Deserialize)]
pub(super) struct Host {
	pub server: String,
}
pub(super) async fn draft(State(h): State<Hub>, Query(q): Query<Host>) -> Result<Json<Value>, Code> {
	h.query(&q.server, Call::Draft).await
}
pub(super) async fn persist(
	State(h): State<Hub>,
	Query(q): Query<Host>,
	Json(body): Json<Value>,
) -> Result<Code, Code> {
	let _ = h.query(&q.server, Call::StoreDraft { body }).await?;
	Ok(Code::NO_CONTENT)
}
