// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Code, Hub, Json, State, Value, wire::valid_id};
use crate::janus_definition::Definition;
use axum::extract::{Path, Query};
use serde::Deserialize;
type Reply = Result<Code, Code>;

#[derive(Deserialize)]
pub(super) struct Scope {
	server: Option<String>,
	revision: Option<i64>,
	#[serde(default)]
	activate: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Toggle {
	disabled: bool,
}

async fn send(h: Hub, s: Scope, op: Call) -> Reply {
	let Json(result) = h.query(s.server.as_ref().unwrap_or(&h.primary()), op).await?;
	if result == Value::Bool(false) {
		Err(Code::CONFLICT)
	} else {
		Ok(Code::NO_CONTENT)
	}
}

pub(super) async fn save(
	State(h): State<Hub>,
	Query(mut s): Query<Scope>,
	Path(id): Path<String>,
	Json(task): Json<Definition>,
) -> Reply {
	let now = std::time::UNIX_EPOCH
		.elapsed()
		.map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
	if !valid_id(&id)
		|| !task.valid(now.as_millis() as u64)
		|| s.server.as_ref().is_some_and(|server| server != &task.server)
	{
		return Err(Code::BAD_REQUEST);
	}
	s.server = Some(task.server.clone());
	let revision = s.revision;
	let activate = super::changes::activation(&task, revision, s.activate);
	send(
		h,
		s,
		Call::Save {
			id,
			task,
			revision,
			activate,
		},
	)
	.await
}
pub(super) async fn toggle(
	State(h): State<Hub>,
	Query(s): Query<Scope>,
	Path(id): Path<String>,
	Json(t): Json<Toggle>,
) -> Reply {
	let revision = s.revision.ok_or(Code::BAD_REQUEST)?;
	if !valid_id(&id) {
		return Err(Code::BAD_REQUEST);
	}
	send(
		h,
		s,
		Call::Toggle {
			id,
			revision,
			disabled: t.disabled,
		},
	)
	.await
}
pub(super) async fn remove(State(h): State<Hub>, Query(s): Query<Scope>, Path(id): Path<String>) -> Reply {
	let revision = s.revision;
	send(h, s, Call::Remove { id, revision }).await
}
