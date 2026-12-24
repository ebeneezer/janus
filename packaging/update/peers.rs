// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Public,
	network::{self, Peer},
	storage,
};
use crate::{
	janus_catalog::{tls, transport::Remote},
	janus_client::file,
};
use futures_util::{StreamExt, stream};
use std::path::Path;

pub(super) async fn poll() -> Vec<Peer> {
	let Ok(cfg) = file::load() else {
		tracing::warn!("release peers unavailable");
		return vec![];
	};
	if cfg.servers.is_empty() {
		return vec![];
	}
	let Ok(tls) = tls::connect(&cfg.identity, true) else {
		tracing::warn!("release identity unavailable");
		return vec![];
	};
	stream::iter(
		cfg.servers
			.into_iter()
			.filter_map(|(name, addr)| tls::for_host(&cfg.identity, &name, &tls).ok().map(|t| (addr, t))),
	)
	.map(|(address, tls)| network::poll(Remote { address, tls }))
	.buffer_unordered(8)
	.filter_map(std::future::ready)
	.collect()
	.await
}
pub(super) async fn distribute(targets: &[Peer], active: u64, local: &Path, key: &Public) {
	if !targets.iter().any(|(_, n)| *n < active) {
		return;
	}
	if let Ok(data) = storage::read(local)
		&& key.verify(&data) == Some(active)
	{
		let payload = axum::body::Bytes::from(data);
		stream::iter(targets.iter().filter(|(_, n)| *n < active))
			.for_each_concurrent(4, |(peer, _)| network::put(peer, payload.clone()))
			.await;
	}
}
