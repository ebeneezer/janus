// SPDX-License-Identifier: GPL-3.0-or-later
use axum::{body::Body, http::header::CONTENT_TYPE, response::Response};
use futures_util::StreamExt;
use std::time::Duration;

/// Stop open browser event streams when the session expires.
pub(super) fn bound(response: Response, life: Duration, prior: tokio_util::sync::CancellationToken) -> Response {
	if response
		.headers()
		.get(CONTENT_TYPE)
		.is_some_and(|h| h.as_bytes().starts_with(b"text/event-stream"))
	{
		let wait = async move {
			tokio::select! {_=prior.cancelled()=>{},_=tokio::time::sleep(life)=>{}}
		};
		response.map(|body| Body::from_stream(body.into_data_stream().take_until(wait)))
	} else {
		response
	}
}
pub(super) fn headers(result: &mut Response) {
	use axum::http::header::{self, HeaderValue};
	let h = result.headers_mut();
	h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
	h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
	h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
	h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
}
