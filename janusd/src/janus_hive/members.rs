// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, Json, Remote, Result, Router};
use crate::{configuration::Server, janus_catalog::devices::Counter, janus_host};
use axum::extract::{ConnectInfo, Query};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, net::IpAddr};
mod pins;
pub(crate) use pins::all as client_pins;
type Members = Vec<(IpAddr, String)>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum Snapshot {
	Current {
		source: Option<String>,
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
	let source = Some(cfg.name.clone());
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
					Some(2) => Snapshot::Current {
						source,
						clients,
						revoked,
					},
					None => Snapshot::Initial(clients),
					_ => return Err(Code::BAD_REQUEST),
				}))
			},
		),
	)
}
pub(super) async fn sync(peer: &Remote, name: &str) -> Result<()> {
	let epoch = super::feed::epoch();
	let req = hyper::Request::get("/api/hive/members?v=2");
	let data = tokio::time::timeout(std::time::Duration::from_secs(5), peer.send(req, vec![])).await??;
	let (source, clients, revoked) = match serde_json::from_value(data)? {
		Snapshot::Current {
			source,
			clients,
			revoked,
		} => (source, clients, revoked),
		Snapshot::Initial(clients) => (None, clients, BTreeSet::new()),
	};
	super::feed::observe(epoch, name, (source.as_deref() == Some(name)).then_some(&revoked));
	tokio::spawn(janus_host::member::merge(peer.address, revoked, clients)).await?
}
