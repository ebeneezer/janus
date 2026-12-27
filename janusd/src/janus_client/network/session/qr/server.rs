// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use axum::Json;
use axum::http::HeaderMap;
mod receipts;
pub(super) use receipts::Receipts;

fn id(headers: &HeaderMap) -> Result<Option<u128>, Code> {
	let Some(raw) = headers.get("janus-import") else {
		return Ok(None);
	};
	let bytes = raw.as_bytes();
	if bytes.len() != 32 || !bytes.iter().all(u8::is_ascii_hexdigit) {
		return Err(Code::BAD_REQUEST);
	}
	u128::from_str_radix(raw.to_str().map_err(|_| Code::BAD_REQUEST)?, 16)
		.map(Some)
		.map_err(|_| Code::BAD_REQUEST)
}

/// This read-only lookup uses the same browser authorization as the upload.
pub(super) async fn status(Extension(log): Extension<Receipts>, headers: HeaderMap) -> Result<Json<String>, Code> {
	let key = id(&headers)?.ok_or(Code::BAD_REQUEST)?;
	log.status(key).map(Json)
}

pub(super) async fn add(
	State(h): State<Hub>,
	Extension(log): Extension<Receipts>,
	Query(size): Query<frame::Size>,
	req: Request,
) -> Result<Response, Code> {
	if h.names().is_empty() {
		return Err(Code::CONFLICT);
	}
	let request = id(req.headers())?;
	let key = frame::decode(size, req).await?;
	let Some(id) = request else {
		admit::expand::server(h, key).await?;
		return Ok(Code::NO_CONTENT.into_response());
	};
	let finish = log.begin(id)?;
	// A browser disconnect cannot discard the result once admission has started.
	tokio::spawn(async move {
		let result = admit::expand::server(h, key).await;
		finish(result.clone());
		result.map(|name| Json(name).into_response())
	})
	.await
	.map_err(|_| FAILED)?
}
