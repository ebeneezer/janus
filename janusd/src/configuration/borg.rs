// SPDX-License-Identifier: GPL-3.0-or-later
//! Probe the local executable used by every Borg command. Never consult client settings.
use janusd::{
	janus_borg::{BorgSeries, series_from_version_string},
	janus_telemetry::{Stage, Telemetry},
};
use std::{
	process::Stdio,
	sync::RwLock,
	time::{Duration, Instant},
};
use tokio::{process::Command, time::timeout};

static VERSION: RwLock<Option<String>> = RwLock::new(None);
pub(crate) fn version() -> Option<String> {
	VERSION.read().unwrap().clone()
}
pub(crate) fn series() -> Option<String> {
	let line = VERSION.read().unwrap();
	Some(
		match series_from_version_string(line.as_deref()?)? {
			BorgSeries::V1_4 => "1",
			BorgSeries::V2_0B => "2",
		}
		.into(),
	)
}
pub(crate) async fn detect(stats: Option<&Telemetry>) {
	let started = Instant::now();
	let version = probe().await;
	if let Some(stats) = stats {
		stats.record(Stage::BorgProbe, started.elapsed(), 0, 0, version.is_none());
	}
	if version.is_none() && (stats.is_some() || self::version().is_some()) {
		tracing::warn!("No supported local Borg executable. Borg operations disabled.");
	}
	*VERSION.write().unwrap() = version;
}
pub(crate) async fn probe() -> Option<String> {
	let mut cmd = Command::new("borg");
	cmd.arg("--version").kill_on_drop(true).stdin(Stdio::null());
	let out = timeout(Duration::from_secs(5), cmd.output()).await.ok()?.ok()?;
	if !out.status.success() {
		return None;
	}
	let line = std::str::from_utf8(&out.stdout).ok()?.lines().next()?;
	series_from_version_string(line)?;
	Some(line.into())
}
