// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::time::{Duration, timeout};

#[derive(Serialize, Deserialize)]
pub(super) struct Vote {
	name: String,
	servers: BTreeSet<String>,
	founder: bool,
	claimed: bool,
	pub pin: Option<String>,
}

fn vote(c: &Server) -> Vote {
	Vote {
		name: c.name.clone(),
		servers: c.replicas.keys().chain([&c.name]).cloned().collect(),
		founder: c.hive_founded == Some(true),
		claimed: c.web_ca.is_some(),
		pin: match &c.web_ca {
			Some(WebCa::Issuer { root, .. }) => Some(devices::fingerprint(root.as_bytes())),
			_ => None,
		},
	}
}

pub(super) async fn status(ConnectInfo(peer): ConnectInfo<Counter>) -> Reply<Vote> {
	if !peer.2 {
		return Err(Code::FORBIDDEN);
	}
	Ok(Json(vote(&current().map_err(|_| Code::SERVICE_UNAVAILABLE)?)))
}

pub(super) async fn fetch(c: &Server, name: &str) -> Result<Vote> {
	let r = Remote::new(c.replicas[name], tls::outbound(c, name)?, None);
	let req = r.send(hyper::Request::get(PATH), vec![]);
	let v: Vote = serde_json::from_value(timeout(Duration::from_secs(3), req).await??)?;
	if v.name != name || v.servers != vote(c).servers {
		return Err("inconsistent Hive".into());
	}
	Ok(v)
}

/// A complete legacy Hive elects once. Any earlier claim blocks a new root.
pub(super) async fn eligible(c: &Server) -> Result<bool> {
	let votes = futures_util::future::try_join_all(c.replicas.keys().map(|n| fetch(c, n))).await?;
	Ok(selected(c, &votes))
}

fn selected(c: &Server, votes: &[Vote]) -> bool {
	let local = vote(c);
	!local.claimed
		&& votes
			.iter()
			.all(|v| !v.claimed && (!local.founder, &local.name) < (!v.founder, &v.name))
}

#[cfg(test)]
mod tests;
