// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::time::{Duration, timeout};

pub(super) async fn pin(ConnectInfo(peer): ConnectInfo<Counter>, Json(pin): Json<String>) -> Reply<bool> {
	if !peer.2 {
		return Err(Code::FORBIDDEN);
	}
	let c = current().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let pins = devices::load(&c, None).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let (name, _) = pins
		.iter()
		.find(|(_, d)| d.replica && d.id == peer.1)
		.ok_or(Code::FORBIDDEN)?;
	if let Some(prior) = &c.web_ca {
		return if prior == &(WebCa::Replica { pin }) {
			Ok(Json(true))
		} else {
			Err(Code::CONFLICT)
		};
	}
	let v = election::fetch(&c, name).await.map_err(|_| Code::CONFLICT)?;
	if v.pin.as_ref() != Some(&pin) {
		return Err(Code::CONFLICT);
	}
	store(&c, WebCa::Replica { pin })
		.await
		.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	Ok(Json(true))
}

/// A witness cannot become a replacement issuer, even after the original server leaves.
pub(super) async fn confirm(c: &Server, name: &str, root: &str) -> Result<()> {
	let r = Remote::new(c.replicas[name], tls::outbound(c, name)?, None);
	let body = serde_json::to_vec(&devices::fingerprint(root.as_bytes()))?;
	let req = r.send(hyper::Request::put(PATH), body);
	if timeout(Duration::from_secs(6), req).await?? != true {
		return Err("web root not confirmed".into());
	}
	Ok(())
}
