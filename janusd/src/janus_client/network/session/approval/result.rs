// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::response::{IntoResponse, Response};

pub(super) async fn finish(
	State(h): State<Hub>,
	Extension(auth): Extension<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	token: String,
) -> Result<Response, Code> {
	let pending = auth
		.requests
		.lock()
		.await
		.get(&token)
		.cloned()
		.filter(|v| v.expires > Instant::now() && v.scope == scope)
		.ok_or(Code::GONE)?;
	if h.requests().iter().any(|p| p.id == pending.id) {
		return Ok(Code::ACCEPTED.into_response());
	}
	let answer = send(&pending.issuer, "result", json!({"id":pending.id})).await?;
	if answer == "pending" {
		return Ok(Code::ACCEPTED.into_response());
	}
	let item = auth.requests.lock().await.remove(&token).ok_or(Code::GONE)?;
	if answer != "allow" || item.expires <= Instant::now() || item.id != pending.id || item.scope != scope {
		return Err(Code::GONE);
	}
	auth.paired(None)?;
	let cookie = auth.cookie(&scope, link.local.port(), cookie::now());
	Ok((Code::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}
