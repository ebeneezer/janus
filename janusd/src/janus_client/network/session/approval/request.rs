// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) async fn begin(
	State(h): State<Hub>,
	Extension(auth): Extension<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
) -> Result<Json<serde_json::Value>, Code> {
	let issuer = h
		.issuer()
		.ok_or_else(|| if h.names().is_empty() { Code::CONFLICT } else { OFFLINE })?;
	let mut pending = auth.requests.try_lock().map_err(|_| BUSY)?;
	let now = Instant::now();
	pending.retain(|_, p| p.expires > now);
	if pending.len() >= 4 || pending.values().any(|v| v.scope == scope) {
		return Err(BUSY);
	}
	let token = super::super::super::change::revision().map_err(|_| OFFLINE)?;
	let data = send(&issuer, "request", json!({"peer":link.peer})).await?;
	let prompt: Prompt = serde_json::from_value(data).map_err(|_| OFFLINE)?;
	if prompt.peer != link.peer.to_string()
		|| prompt.id.len() != 32
		|| !prompt.id.bytes().all(|c| c.is_ascii_hexdigit())
		|| prompt.code != prompt.id[..6]
	{
		return Err(OFFLINE);
	}
	pending.insert(
		token.clone(),
		Pending {
			scope,
			expires: now + Duration::from_secs(120),
			issuer,
			id: prompt.id,
		},
	);
	Ok(Json(
		json!({"token":token,"code":prompt.code,"client":prompt.client,"peer":prompt.peer}),
	))
}
