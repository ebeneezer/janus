// SPDX-License-Identifier: GPL-3.0-or-later
pub(crate) use super::identities::{fingerprint, load};
use axum::body::HttpBody;
use axum::{
	Json, Router,
	extract::{ConnectInfo, Request},
	middleware::{Next, from_fn},
	response::Response,
	routing::get,
};
use janusd::janus_telemetry::Sample;
use std::{collections::BTreeMap, net::IpAddr, sync::Arc, time::Instant};
use tokio_rustls::rustls::pki_types::CertificateDer;

pub(crate) struct Device {
	pub ip: IpAddr,
	pub id: String,
	pub replica: bool,
	pub cert: CertificateDer<'static>,
	pub metric: Arc<Sample>,
	pub revoked: tokio_util::sync::CancellationToken,
}
pub(crate) type Devices = BTreeMap<String, Device>;
#[derive(Clone, Debug)]
pub(crate) struct Counter(pub Arc<Sample>, pub String, pub bool);
async fn record(ConnectInfo(c): ConnectInfo<Counter>, req: Request, next: Next) -> Response {
	let now = Instant::now();
	let resp = next.run(req).await;
	let bytes = resp
		.headers()
		.get("content-length")
		.and_then(|s| s.to_str().ok()?.parse().ok())
		.or_else(|| resp.body().size_hint().exact())
		.unwrap_or(0);
	c.0.add(now.elapsed(), 0, bytes, !resp.status().is_success());
	resp
}
pub(crate) fn routes(api: Router, devices: Arc<Devices>) -> Router {
	api.layer(from_fn(record)).route(
		"/api/telemetry/clients",
		get(move || async move {
			Json(
				devices
					.iter()
					.filter(|(_, d)| !d.replica)
					.map(|(name, d)| (name.clone(), d.metric.snapshot()))
					.collect::<BTreeMap<_, _>>(),
			)
		}),
	)
}

impl Device {
	pub(super) fn matches(&self, other: &Self) -> bool {
		self.cert == other.cert && self.replica == other.replica && (!self.replica || self.ip == other.ip)
	}
}
/// Stop every session of removed devices, including streams draining from prior configurations.
pub(crate) fn retire(old: &Devices, next: &Devices) {
	for p in old.values() {
		if !next.values().any(|d| d.matches(p)) {
			p.revoked.cancel();
		}
	}
}
