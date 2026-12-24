// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::{Counter, Reply, reply};
use crate::janus_hive::Hub;
use axum::{
	Json, Router,
	extract::{ConnectInfo, Path, State},
	http::StatusCode as Code,
	routing::post,
};
use tokio::time::{Duration, timeout};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct New {
	name: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	confirm: Option<String>,
}

pub(in crate::janus_host) fn server(app: Router) -> Router {
	app.route(
		"/api/host/repositories",
		post(add).delete(add).layer(axum::extract::DefaultBodyLimit::max(512)),
	)
}

async fn add(ConnectInfo(device): ConnectInfo<Counter>, method: axum::http::Method, Json(data): Json<New>) -> Reply {
	if device.2 {
		return Err(Code::FORBIDDEN);
	}
	let task = async move {
		if method == "DELETE"
			&& let Some(confirm) = data.confirm
		{
			super::remove::apply(data.name, device.1, confirm).await
		} else if method == "POST" && data.confirm.is_none() {
			super::provision::apply(data.name, device.1).await
		} else {
			Err("Confirm the repository name.")
		}
	};
	reply(tokio::spawn(task).await.map_err(|_| Code::INTERNAL_SERVER_ERROR)?)
}

pub(in crate::janus_host) fn client(app: Router, hub: Hub) -> Router {
	app.merge(
		Router::new()
			.route(
				"/api/client/hosts/{name}/repositories",
				post(forward)
					.delete(forward)
					.layer(axum::extract::DefaultBodyLimit::max(512)),
			)
			.with_state(hub),
	)
}

async fn forward(
	State(hub): State<Hub>,
	Path(name): Path<String>,
	method: axum::http::Method,
	Json(data): Json<New>,
) -> Reply {
	let peer = hub.peer(&name).ok_or(Code::NOT_FOUND)?;
	let body = serde_json::to_vec(&data).map_err(|_| Code::BAD_REQUEST)?;
	let req = hyper::Request::builder().method(method).uri("/api/host/repositories");
	timeout(Duration::from_secs(50), peer.send(req, body))
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map(Json)
		.map_err(|_| Code::BAD_GATEWAY)
}
