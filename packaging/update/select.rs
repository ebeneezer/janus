// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
	Public, Result,
	network::{self, Peer},
	storage,
};
use axum::body::Bytes;
use std::path::PathBuf;

pub(super) struct Choice {
	pub(super) number: u64,
	pub(super) data: Bytes,
}
impl Choice {
	pub(super) async fn online(&mut self, key: &Public, failed: u64) {
		let check = super::github::fetch(self.number, failed, key);
		match tokio::time::timeout(std::time::Duration::from_secs(45), check).await {
			Ok(Ok(Some(bytes))) => {
				self.consider(key, failed, Ok(bytes));
				tracing::info!(release = self.number, "verified GitHub package");
			}
			Ok(Ok(None)) => {}
			Ok(Err(e)) => tracing::warn!("GitHub release unavailable: {e}"),
			Err(_) => tracing::warn!("GitHub release timed out"),
		}
	}
	fn consider(&mut self, key: &Public, failed: u64, input: Result<Bytes>) {
		if let Ok(data) = input
			&& let Some(n) = key.verify(&data)
		{
			if n > self.number && n != failed {
				self.number = n;
				self.data = data
			}
		} else {
			tracing::warn!("release rejected")
		}
	}
	pub(super) async fn find(key: &Public, active: u64, failed: u64, sources: &[PathBuf], targets: &[Peer]) -> Self {
		let mut best = Self {
			number: active,
			data: Bytes::new(),
		};
		for path in sources {
			best.consider(key, failed, storage::read(path).map(Into::into));
		}
		for (peer, n) in targets {
			if *n > active {
				best.consider(key, failed, network::get(peer).await)
			}
		}
		best
	}
}
