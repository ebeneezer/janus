// SPDX-License-Identifier: GPL-3.0-or-later
//! Browser approvals live only in the current authenticated server epoch.
use super::{Arc, BTreeMap, Code, Json, Prompt, Remote, Router, State, feed, wire_stream};
use crate::{
	configuration::Server,
	janus_catalog::{
		devices::{self, Counter},
		tls,
	},
};
use axum::{
	extract::ConnectInfo,
	routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
	net::IpAddr,
	sync::{Mutex, Weak},
};
use tokio::{
	sync::{Notify, watch},
	time::{Duration, Instant, timeout},
};
#[cfg(test)]
mod access_tests;
mod api;
mod local;
mod publish;
mod replica;
mod state;
mod stream;
#[cfg(test)]
mod tests;
mod vote;

const TTL: Duration = Duration::from_secs(120);
const LIMIT: usize = 4;
const RELAY: &str = "/api/hive/browser/relay";
const LIST: &str = "/api/hive/browser/list";
type Shared = Arc<Broker>;
type Snapshot = Vec<(Prompt, Instant)>;

struct Broker {
	clients: BTreeMap<String, String>,
	peers: BTreeMap<String, Remote>,
	book: Mutex<Option<Book>>,
	changed: Notify,
	own: watch::Sender<Option<Snapshot>>,
}
#[derive(Default)]
struct Book {
	local: Vec<Ticket>,
	copies: BTreeMap<String, Snapshot>,
}
struct Ticket {
	prompt: Prompt,
	creator: String,
	end: Instant,
	answer: Option<bool>,
}

/// Expose the broker only on the authenticated Hive router.
pub(super) fn attach(app: Router, c: &Server, workers: &mut tokio::task::JoinSet<()>) -> super::Result<Router> {
	let broker = state::start(c, workers)?;
	let routes = Router::new()
		.route("/api/hive/browser/request", post(api::request))
		.route("/api/hive/browser/result", post(api::result))
		.route("/api/hive/browser/decide", post(vote::decide))
		.route(RELAY, post(vote::relay))
		.route(LIST, get(stream::list))
		.layer(axum::extract::DefaultBodyLimit::max(512))
		.with_state(broker);
	Ok(app.merge(routes))
}
