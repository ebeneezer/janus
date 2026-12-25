// SPDX-License-Identifier: GPL-3.0-or-later
use axum::{
	Json, Router,
	extract::{DefaultBodyLimit, State},
	http::StatusCode,
	routing::get,
};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
	pub selected: Value,
	pub revision: String,
}
pub(super) type Answer = Result<Value, &'static str>;
type Message = (Option<Change>, oneshot::Sender<Answer>);
type Queue = mpsc::Sender<Message>;
type Response = Result<Json<Value>, (StatusCode, Json<Value>)>;

pub(super) fn attach(app: Router) -> (Router, mpsc::Receiver<Message>) {
	let (send, recv) = mpsc::channel(8);
	let route = get(read).put(save).layer(DefaultBodyLimit::max(8192));
	(
		app.merge(Router::new().route("/api/client/interfaces", route).with_state(send)),
		recv,
	)
}
async fn read(State(q): State<Queue>) -> Response {
	request(q, None).await
}
async fn save(State(q): State<Queue>, Json(data): Json<Change>) -> Response {
	request(q, Some(data)).await
}
async fn request(q: Queue, data: Option<Change>) -> Response {
	let (tx, rx) = oneshot::channel();
	let busy = || {
		(
			StatusCode::SERVICE_UNAVAILABLE,
			Json(json!({"error":"Client settings busy."})),
		)
	};
	q.try_send((data, tx)).map_err(|_| busy())?;
	rx.await
		.map_err(|_| busy())?
		.map(Json)
		.map_err(|e| (StatusCode::BAD_REQUEST, Json(json!({"error":e}))))
}

impl Change {
	pub(super) fn names(self, available: &std::collections::BTreeSet<String>) -> Result<Vec<String>, &'static str> {
		let error = "Select available interfaces or All interfaces.";
		if self.selected.is_null() {
			return Ok(vec![]);
		}
		let mut names: Vec<String> = serde_json::from_value(self.selected).map_err(|_| error)?;
		names.sort();
		if names.is_empty() || names.windows(2).any(|n| n[0] == n[1]) || names.iter().any(|n| !available.contains(n)) {
			return Err(error);
		}
		Ok(names)
	}
}
