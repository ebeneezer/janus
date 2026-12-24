// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Archive, Ids, Prior, Result};
use crate::janus_index::{Source, Value};
pub(in crate::janus_index) async fn encode(
	src: &Source,
	hash: String,
	a: Archive,
	ids: Ids,
	prior: Value,
) -> Result<(i64, u64, u64)> {
	let prior: Prior = serde_json::from_value(prior)?;
	let work = if a.dump.is_some() || prior.identical(&a.chunks) {
		None
	} else {
		Some(src.dump(&a.name).await?)
	};
	let path = src.dir.path().to_owned();
	tokio::task::spawn_blocking(move || super::run(&path, work, hash, a, ids, prior)).await?
}
