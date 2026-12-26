// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, Hub, Json, State};
use hyper::Request;
use tokio::time::{Duration, timeout};

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(in super::super) struct Answer {
	id: String,
	allow: bool,
}

pub(in super::super) async fn decide(State(h): State<Hub>, Json(answer): Json<Answer>) -> Code {
	let targets: Vec<_> = h
		.prompts
		.read()
		.unwrap()
		.iter()
		.filter(|(_, list)| list.iter().any(|p| p.id == answer.id))
		.filter_map(|(name, _)| h.peer(name))
		.collect();
	if targets.is_empty() {
		return Code::GONE;
	}
	let Ok(body) = serde_json::to_vec(&answer) else {
		return Code::BAD_REQUEST;
	};
	for p in targets {
		let send = p.send(Request::post("/api/hive/browser/decide"), body.clone());
		if let Ok(Ok(value)) = timeout(Duration::from_secs(5), send).await {
			if value == true {
				return Code::NO_CONTENT;
			}
			if value == false {
				return Code::GONE;
			}
		}
	}
	Code::SERVICE_UNAVAILABLE
}
