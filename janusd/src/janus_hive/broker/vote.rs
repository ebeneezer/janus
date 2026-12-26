// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// An authenticated member's choice.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Vote {
	id: String,
	allow: bool,
}

/// Only a server may attest the deciding client's identity.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Relay {
	device: String,
	vote: Vote,
}

/// Apply locally or forward once to the authenticated origin.
pub(super) async fn decide(
	State(b): State<Shared>,
	ConnectInfo(c): ConnectInfo<Counter>,
	Json(v): Json<Vote>,
) -> Result<Json<bool>, Code> {
	b.name(&c)?;
	let target = b.edit(|book| {
		if book.local.iter().any(|t| t.prompt.id == v.id) {
			return Err(book.decide(&v.id, v.allow));
		}
		book
			.copies
			.iter()
			.find(|(_, rows)| rows.iter().any(|(p, _)| p.id == v.id))
			.and_then(|(name, _)| b.peers.get(name))
			.ok_or(false)
	})?;
	let peer = match target {
		Ok(p) => p,
		Err(done) => return Ok(Json(done)),
	};
	let body = serde_json::to_vec(&Relay { device: c.1, vote: v }).map_err(|_| Code::BAD_REQUEST)?;
	match timeout(Duration::from_secs(8), peer.send(hyper::Request::post(RELAY), body)).await {
		Ok(Ok(super::super::Value::Bool(ok))) => Ok(Json(ok)),
		_ => Err(Code::BAD_GATEWAY),
	}
}

/// Never route a forwarded decision to another server.
pub(super) async fn relay(
	State(b): State<Shared>,
	ConnectInfo(c): ConnectInfo<Counter>,
	Json(r): Json<Relay>,
) -> Result<Json<bool>, Code> {
	if !c.2 || !b.clients.contains_key(&r.device) {
		return Err(Code::FORBIDDEN);
	}
	b.edit(|book| Json(book.decide(&r.vote.id, r.vote.allow)))
}
