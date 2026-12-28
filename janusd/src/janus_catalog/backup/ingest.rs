// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, Config, Counter, pipe};
use axum::{
	Extension,
	body::Body,
	extract::{ConnectInfo, Path, State},
	http::HeaderMap,
};
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
use std::time::Instant;
pub(super) async fn receive(
	State((devices, targets, policy, slots)): State<Config>,
	ConnectInfo(p): ConnectInfo<Counter>,
	Path(name): Path<String>,
	Extension(stats): Extension<Telemetry>,
	headers: HeaderMap,
	body: Body,
) -> Result<Code, Code> {
	let device = devices
		.iter()
		.find(|(_, d)| d.id == p.1)
		.ok_or(Code::FORBIDDEN)?
		.0
		.clone();
	let (path, id) = targets.get(&name).ok_or(Code::NOT_FOUND)?.clone();
	let series = super::series::name(&p.1, &headers)?;
	let activity = crate::janus_activity::begin().await;
	let access = crate::janus_host::access(&name)
		.try_read_owned()
		.map_err(|_| Code::CONFLICT)?;
	let guard = super::admission::reserve(&path, &headers).await?;
	let slot = slots.acquire_owned().await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	tokio::spawn(async move {
		let start = Instant::now();
		let result = pipe::send(&path, id, (device, series), body, policy).await;
		drop((access, guard, slot));
		crate::janus_index::changed(&name);
		let (files, bytes) = result.as_ref().copied().unwrap_or_default();
		stats.record(Stage::BackupWrite, start.elapsed(), files, bytes, result.is_err());
		result.map_err(|_| {
			tracing::warn!(repo=%name,"backup was not confirmed");
			Code::BAD_GATEWAY
		})?;
		p.0.add(start.elapsed(), files, bytes, false);
		stats.transfer(Flow::Backup, files, bytes);
		tracing::info!(repo=%name,files,bytes,"backup committed");
		drop(activity);
		Ok(Code::CREATED)
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
