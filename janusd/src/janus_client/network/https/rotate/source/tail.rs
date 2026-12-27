// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod consent;

pub(super) async fn select(addr: SocketAddr, old: &file::Client, r: &mut Running, mode: Mode) -> Check<bool> {
	if old
		.web_interfaces
		.as_ref()
		.is_some_and(|v| !v.is_empty() && !v.iter().any(|n| n == "tailscale0"))
	{
		return Ok(false);
	}
	if mode == Mode::Automatic
		&& addr.ip().is_unspecified()
		&& !old.web_interfaces.as_ref().is_some_and(|v| v == &["tailscale0"])
	{
		return Ok(false);
	}
	let Some(host) = tailscale::detect(addr).await else {
		return Ok(false);
	};
	if !consent::allowed(mode, old, &host) {
		return Ok(false);
	}
	if let Some(m) = &old.tls_state
		&& m.provider == "Tailscale"
		&& m.check > now()
		&& let Some(c) = &old.https
		&& c.name == host
		&& !c.local
		&& c.load().is_ok()
	{
		r.activate(c.clone(), "Tailscale", m.renew)?;
		return Ok(true);
	}
	let c = tailscale::obtain(&host)
		.await
		.map_err(|_| "Check Tailscale certificate access for the service account.")?;
	let until = c.load().map_err(|_| INVALID)?.until;
	let mut next = old.clone();
	let m = next.tls_state.get_or_insert_default();
	m.provider = "Tailscale".into();
	m.issuer.clear();
	m.check = now() + ((until - now()) / 3).clamp(60, 86400);
	m.renew = m.check;
	r.store(old, next, c)?;
	Ok(true)
}
