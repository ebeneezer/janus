// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::sync::Mutex;

static FIRST: Mutex<()> = Mutex::const_new(());

pub(super) async fn prepare(c: Server) -> std::result::Result<(), Code> {
	if matches!(c.web_ca, Some(WebCa::Replica { .. })) {
		return Err(Code::CONFLICT);
	}
	let guard = FIRST.lock().await;
	let c = current().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	if c.web_ca.is_none() {
		if !election::eligible(&c).await.unwrap_or(false) {
			return Err(Code::CONFLICT);
		}
		let secret = wrap::secret().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		let ca = authority::generate(&secret).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		store(&c, ca).await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	}
	let c = current().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let Some(mut ca @ WebCa::Issuer { .. }) = c.web_ca.clone() else {
		return Err(Code::CONFLICT);
	};
	confirm(&c, &mut ca).await.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	drop(guard);
	Ok(())
}

async fn confirm(c: &Server, ca: &mut WebCa) -> Result<()> {
	let WebCa::Issuer { root, confirmed, .. } = ca else {
		return Err("missing issuer".into());
	};
	let pins = devices::load(c, None)?;
	let pending: Vec<_> = pins
		.iter()
		.filter(|(_, d)| d.replica && !confirmed.contains(&d.id))
		.collect();
	if pending.is_empty() {
		return Ok(());
	}
	futures_util::future::try_join_all(pending.iter().map(|(name, _)| witness::confirm(c, name, root))).await?;
	confirmed.extend(pending.iter().map(|(_, d)| d.id.clone()));
	store(c, ca.clone()).await
}
