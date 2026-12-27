// SPDX-License-Identifier: GPL-3.0-or-later
//! Never reopen initial enrollment just because an existing client has no live peers.
use super::{Code, Extension, Hub, Sessions, State};
use crate::janus_client::file;

pub(in super::super) const READY: &str = "/api/client/join/ready";
pub(in super::super) const JOIN: &str = "/api/client/join/qr";

fn fresh(cfg: &file::Client) -> bool {
	!cfg.paired && cfg.servers.is_empty() && (cfg.identity.is_empty() || cfg.identity.contains_key("pending"))
}

pub(super) fn check(auth: &Sessions, hub: &Hub) -> Result<(), Code> {
	if auth.prior.is_cancelled() || !hub.names().is_empty() {
		return Err(Code::CONFLICT);
	}
	let cfg = file::load().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	fresh(&cfg).then_some(()).ok_or(Code::CONFLICT)
}

pub(super) async fn status(State(hub): State<Hub>, Extension(auth): Extension<Sessions>) -> Result<Code, Code> {
	check(&auth, &hub)?;
	Ok(Code::NO_CONTENT)
}

#[test]
fn only_unclaimed_or_interrupted_join() {
	let mut cfg = file::Client::default();
	assert!(fresh(&cfg));
	cfg.identity.insert("key.pem".into(), "existing".into());
	assert!(!fresh(&cfg));
	cfg.identity.insert("pending".into(), "retry".into());
	assert!(fresh(&cfg));
	cfg.servers.insert("member".into(), "127.0.0.1:8421".parse().unwrap());
	assert!(!fresh(&cfg));
	cfg.servers.clear();
	cfg.paired = true;
	assert!(!fresh(&cfg));
}
