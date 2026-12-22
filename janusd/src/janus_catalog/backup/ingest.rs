// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Code, Config, Counter, pipe};
use axum::{
	Extension,
	body::Body,
	extract::{ConnectInfo, Path, State},
};
use janusd::janus_telemetry::{Flow, Stage, Telemetry};
use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, LazyLock, Mutex},
	time::Instant,
};
type Lock = Arc<tokio::sync::Mutex<()>>;
static LOCKS: LazyLock<Mutex<HashMap<PathBuf, Lock>>> = LazyLock::new(Default::default);
pub(super) async fn receive(
	State((devices, targets, policy, slots)): State<Config>,
	ConnectInfo(p): ConnectInfo<Counter>,
	Path(name): Path<String>,
	Extension(stats): Extension<Telemetry>,
	body: Body,
) -> Result<Code, Code> {
	let device = devices
		.iter()
		.find(|(_, d)| !p.2 && d.id == p.1)
		.ok_or(Code::FORBIDDEN)?
		.0
		.clone();
	let (path, id) = targets.get(&name).ok_or(Code::FORBIDDEN)?.clone();
	let access = crate::janus_host::access(&name)
		.try_read_owned()
		.map_err(|_| Code::CONFLICT)?;
	let lock = LOCKS.lock().unwrap().entry(path.clone()).or_default().clone();
	tokio::spawn(async move {
		let _access = access;
		let _guard = lock.lock().await;
		let _slot = slots.acquire().await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		let start = Instant::now();
		let result = pipe::send(&path, id, device, body, policy).await;
		let (files, bytes) = result.as_ref().copied().unwrap_or_default();
		stats.record(Stage::BackupWrite, start.elapsed(), files, bytes, result.is_err());
		result.map_err(|_| {
			tracing::warn!(repo=%name,"backup was not confirmed");
			Code::BAD_GATEWAY
		})?;
		p.0.add(start.elapsed(), files, bytes, false);
		stats.transfer(Flow::Backup, files, bytes);
		tracing::info!(repo=%name,files,bytes,"backup committed");
		crate::janus_index::RECHECK.notify_one();
		Ok(Code::CREATED)
	})
	.await
	.map_err(|_| Code::INTERNAL_SERVER_ERROR)?
}
