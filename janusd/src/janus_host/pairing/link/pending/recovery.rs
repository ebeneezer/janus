// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// A lost acknowledgement can be resolved only by the exact peer over pinned mTLS.
pub(super) async fn verify(own: &Card, peer: &Card) -> Result<()> {
	let target = Remote::new(peer.address, wire::connector(own, &peer.ca)?, None);
	let req = target.send(hyper::Request::get(PATH), vec![]);
	let receipt: Card = serde_json::from_value(timeout(Duration::from_secs(4), req).await??)?;
	if &receipt != peer {
		return Err("unconfirmed pairing".into());
	}
	Ok(())
}

pub(in crate::janus_host::pairing::link) async fn receipt(
	ConnectInfo(c): ConnectInfo<Counter>,
) -> std::result::Result<Json<Card>, Code> {
	let file = File::load().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let pins = devices::load(&file.cfg, None).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	if !c.2 || !pins.values().any(|d| d.replica && d.id == c.1) {
		return Err(Code::FORBIDDEN);
	}
	issue::card(&file.cfg).map(Json).map_err(|_| Code::SERVICE_UNAVAILABLE)
}

pub(crate) fn resume(c: &Server) {
	let Some(pending) = &c.pairing else { return };
	let Ok(intent) = serde_json::from_str::<Intent>(pending) else {
		return;
	};
	tokio::spawn(async move {
		let guard = WRITER.lock().await;
		if intent.finish(false).await.is_err() {
			tracing::warn!("server pairing not confirmed")
		}
		drop(guard);
	});
}
