// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, Sessions};
use crate::janus_hive::Hub;
use axum::{Extension, extract::State};

pub(in super::super) async fn status(
	State(h): State<Hub>,
	Extension(auth): Extension<Sessions>,
	Extension(scope): Extension<String>,
	nonce: String,
) -> Result<(Code, String), Code> {
	if !h.names().is_empty() || auth.prior.is_cancelled() {
		return Err(Code::CONFLICT);
	}
	let code = auth.challenge(&scope, &nonce)?;
	if auth.matches(&code) {
		return Ok((Code::NO_CONTENT, String::new()));
	}
	Ok((Code::ACCEPTED, code))
}
