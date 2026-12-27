// SPDX-License-Identifier: GPL-3.0-or-later
//! Forward the verified QR only through this enrolled client’s authenticated Hive connection.
use super::{Code, Duration, Hub, timeout};
use crate::janus_hive::invite::Ticket;
const FAILED: Code = Code::SERVICE_UNAVAILABLE;
pub(crate) async fn server(h: Hub, key: String) -> Result<Code, Code> {
	if key.len() > 16384 {
		return Err(Code::BAD_REQUEST);
	}
	if h.names().is_empty() {
		return Err(Code::CONFLICT);
	}
	let ticket = Ticket::parse(&key).map_err(|_| Code::UNPROCESSABLE_ENTITY)?;
	if h
		.names()
		.iter()
		.any(|n| n == &ticket.server || h.peer(n).is_some_and(|p| p.address == ticket.addr))
	{
		return Err(Code::CONFLICT);
	}
	let peer = h.peer(&h.primary()).ok_or(FAILED)?;
	let request = hyper::Request::post("/api/hive/pair");
	let body = serde_json::to_vec(&key).map_err(|_| Code::UNPROCESSABLE_ENTITY)?;
	let reply = timeout(Duration::from_secs(26), peer.stream(request, body))
		.await
		.map_err(|_| FAILED)?
		.map_err(|_| FAILED)?;
	match reply.status() {
		Code::NO_CONTENT => Ok(Code::NO_CONTENT),
		Code::CONFLICT | Code::TOO_MANY_REQUESTS => Err(reply.status()),
		_ => Err(FAILED),
	}
}
