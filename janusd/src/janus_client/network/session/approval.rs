// SPDX-License-Identifier: GPL-3.0-or-later
//! A browser can request approval but cannot select a Hive or grant itself access.
use super::{Link, Sessions, cookie};
use crate::{
	janus_catalog::transport::Remote,
	janus_hive::{Hub, browser::Prompt},
};
use axum::{
	Extension, Json, Router,
	extract::{DefaultBodyLimit, State},
	http::{StatusCode as Code, header},
	routing::post,
};
use serde_json::json;
use std::{
	collections::BTreeMap,
	sync::Arc,
	time::{Duration, Instant},
};

mod request;
mod result;
pub(super) const REQUEST: &str = "/api/client/browser/request";
pub(super) const RESULT: &str = "/api/client/browser/result";
const BUSY: Code = Code::TOO_MANY_REQUESTS;
const OFFLINE: Code = Code::SERVICE_UNAVAILABLE;

pub(super) type Requests = Arc<tokio::sync::Mutex<BTreeMap<String, Pending>>>;
#[derive(Clone)]
pub(super) struct Pending {
	scope: String,
	expires: Instant,
	issuer: Remote,
	id: String,
}

pub(crate) fn web_grants(app: Router<Hub>) -> Router<Hub> {
	let app = super::qr::attach(app);
	app.route(REQUEST, post(request::begin).layer(DefaultBodyLimit::max(32)))
		.route(RESULT, post(result::finish).layer(DefaultBodyLimit::max(64)))
		.route(
			super::setup::PATH,
			post(super::setup::open).layer(DefaultBodyLimit::max(32)),
		)
}

async fn send(issuer: &Remote, action: &str, value: serde_json::Value) -> Result<serde_json::Value, Code> {
	let call = issuer.send(
		hyper::Request::post(format!("/api/hive/browser/{action}")),
		value.to_string().into_bytes(),
	);
	tokio::time::timeout(Duration::from_secs(7), call)
		.await
		.map_err(|_| OFFLINE)?
		.map_err(|_| OFFLINE)
}
