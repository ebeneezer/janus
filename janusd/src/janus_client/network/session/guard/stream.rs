// SPDX-License-Identifier: GPL-3.0-or-later
use axum::{body::Body, http::header::CONTENT_TYPE, response::Response};
use futures_util::StreamExt;
use std::time::Duration;

/// Stop open browser event streams when the session expires.
pub(super) fn bound(response: Response, life: Duration) -> Response {
	if response
		.headers()
		.get(CONTENT_TYPE)
		.is_some_and(|h| h.as_bytes().starts_with(b"text/event-stream"))
	{
		response.map(|body| Body::from_stream(body.into_data_stream().take_until(tokio::time::sleep(life))))
	} else {
		response
	}
}
