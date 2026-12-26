// SPDX-License-Identifier: GPL-3.0-or-later
//! Only authenticated replicas exchange credentials. Older peers request pins alone.
use super::{Code, Json, Remote, Result, Router};
use crate::{configuration::Server, janus_catalog::devices::Counter, janus_host};
use axum::extract::{ConnectInfo, Query};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, net::IpAddr};
mod pins;
type Members = Vec<(IpAddr, String)>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum Snapshot {
	Current {
		clients: Members,
		revoked: BTreeSet<String>,
	},
	Initial(Members),
}
#[derive(Deserialize)]
struct Version {
	v: Option<u8>,
}
pub(super) fn share(cfg: &Server, app: Router) -> Router {
	let clients = pins::all(cfg);
	let revoked = cfg.revoked.clone();
	app.route(
		"/api/hive/members",
		axum::routing::get(
			move |ConnectInfo(c): ConnectInfo<Counter>, Query(v): Query<Version>| async move {
				if !c.2 {
					return Err(Code::FORBIDDEN);
				}
				Ok(Json(match v.v {
					Some(2) => Snapshot::Current { clients, revoked },
					None => Snapshot::Initial(clients),
					_ => return Err(Code::BAD_REQUEST),
				}))
			},
		),
	)
}
pub(super) async fn sync(peer: &Remote) -> Result<()> {
	let req = hyper::Request::get("/api/hive/members?v=2");
	let data = tokio::time::timeout(std::time::Duration::from_secs(5), peer.send(req, vec![])).await??;
	let (clients, revoked) = match serde_json::from_value(data)? {
		Snapshot::Current { clients, revoked } => (clients, revoked),
		Snapshot::Initial(clients) => (clients, BTreeSet::new()),
	};
	// Settings activation replaces the caller's worker. Finish the atomic install independently.
	tokio::spawn(janus_host::member::merge(peer.address, revoked, clients)).await?
}
