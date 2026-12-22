// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, Layout, Row, State, Value};
use axum::extract::Query;
use serde::Deserialize;

pub(super) async fn load(h: &Hub) -> Result<Option<Row>, Code> {
	let value = h.query(&h.primary, Call::Preferences).await?;
	serde_json::from_value(value.0).map_err(|_| Code::BAD_GATEWAY)
}
pub(super) async fn workspace(State(h): State<Hub>) -> Result<Json<Option<Layout>>, Code> {
	if let Some((time, layout)) = h.first.lock().unwrap().take()
		&& time.elapsed().as_secs() < 10
	{
		return Ok(Json(layout));
	}
	Ok(Json(load(&h).await?.map(|r| r.layout)))
}
pub(super) async fn save(State(h): State<Hub>, Json(layout): Json<Layout>) -> Result<Code, Code> {
	if !layout.valid() {
		return Err(Code::BAD_REQUEST);
	}
	h.first.lock().unwrap().take();
	let base = load(&h).await?.map_or(0, |v| v.revision);
	let _ = h.query(&h.primary, Call::Update { layout, base }).await?;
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
