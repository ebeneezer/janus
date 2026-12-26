// SPDX-License-Identifier: GPL-3.0-or-later
//! A revision wakes all subscribers, including late readers between requests.
use super::{Json, Remote, Result};
use axum::extract::Query;
use tokio::{
	sync::watch,
	time::{Duration, timeout},
};

use std::sync::LazyLock;
static SERVERS: LazyLock<watch::Sender<u64>> =
	LazyLock::new(|| watch::Sender::new(chrono::Utc::now().timestamp_micros().unsigned_abs()));
#[derive(serde::Deserialize)]
pub(super) struct Cursor {
	pub(super) after: u64,
}
pub(super) async fn wait(tx: &watch::Sender<u64>, after: u64) -> Json<u64> {
	let mut rx = tx.subscribe();
	let _ = timeout(Duration::from_secs(15), rx.wait_for(|v| *v != after)).await;
	Json(*rx.borrow())
}
pub(super) async fn changes(Query(c): Query<Cursor>) -> Json<u64> {
	wait(&SERVERS, c.after).await
}
pub(super) async fn next(p: &Remote, after: u64) -> Result<u64> {
	let r = hyper::Request::get(format!("/api/hive/changes?after={after}"));
	Ok(serde_json::from_value(
		timeout(Duration::from_secs(20), p.send(r, vec![])).await??,
	)?)
}
pub(crate) fn activated(c: &crate::configuration::Server, old: Option<&crate::configuration::Server>) {
	let renew = old.is_none_or(|o| {
		o.clients != c.clients
			|| o.database != c.database
			|| o.members != c.members
			|| o.revoked != c.revoked
			|| o.replicas != c.replicas
			|| o.replica_ca != c.replica_ca
			|| o.name != c.name
			|| o.bind != c.bind
	});
	let reset = old.is_none_or(|o| {
		o.revoked != c.revoked
			|| o.replicas != c.replicas
			|| o.replica_ca != c.replica_ca
			|| c.replicas.keys().any(|k| c.members.get(k) != o.members.get(k))
	});
	super::feed::publish(c, renew, reset);
	if renew {
		SERVERS.send_modify(|v| *v += 1);
	}
}
#[cfg(test)]
mod tests;
