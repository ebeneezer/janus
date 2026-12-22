// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, tls};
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
	pub cert: CertificateDer<'static>,
	pub metric: Arc<Sample>,
}
pub(crate) type Devices = BTreeMap<String, Device>;
pub(crate) fn load(peers: &BTreeMap<String, IpAddr>) -> Result<Arc<Devices>> {
	let mut devices = Devices::new();
	for (name, &ip) in peers {
		janusd::janus_ident::validate_name(name)?;
		let cert = tls::certs(&format!("{name}.pem"))?
			.into_iter()
			.next()
			.ok_or("empty certificate")?;
		devices.insert(
			name.clone(),
			Device {
				ip,
				cert,
				metric: Arc::default(),
			},
		);
	}
	Ok(Arc::new(devices))
}

#[derive(Clone, Debug)]
pub(crate) struct Counter(pub Arc<Sample>);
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
					.map(|(name, d)| (name.clone(), d.metric.snapshot()))
					.collect::<BTreeMap<_, _>>(),
			)
		}),
	)
}
