// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod tail;
pub(super) async fn select(addr: SocketAddr, bind: Option<&str>, r: &mut Running) -> Check<()> {
	let old = file::load().map_err(|_| SAVE)?;
	r.restore(&old);
	let mut s = Settings::from(&old);
	if s.mode == Mode::Automatic && !s.host.is_empty() {
		s.mode = if !s.fullchain.is_empty() {
			Mode::Existing
		} else if !s.directory.is_empty() {
			Mode::Custom
		} else {
			Mode::LetsEncrypt
		};
	}
	match s.mode {
		Mode::Existing => return external(s.files(), r),
		Mode::Custom | Mode::LetsEncrypt => {
			s.validate()?;
			return enroll::run(old, s, r).await;
		}
		Mode::Automatic => {
			if let Some(files) = acme::detect(addr, bind) {
				return external(files, r);
			}
		}
		Mode::Hive => return hive::select(addr, &old, r).await,
		Mode::Tailscale => {}
	}
	if s.mode == Mode::Automatic && !old.servers.is_empty() {
		let outcome = hive::select(addr, &old, r).await;
		if r.current.is_some() || old.https.is_some() || old.tls_state.is_some() {
			return outcome;
		}
	}
	if tail::select(addr, &old, r, s.mode).await? {
		return Ok(());
	}
	if s.mode == Mode::Tailscale {
		return Err("Enable Tailscale HTTPS and select its interface.");
	}
	if let Some(c) = &old.https {
		if !c.local {
			return Err("No automatic provider available. Keeping current certificate.");
		}
		if !certificate::needs_renewal(c).unwrap_or(true) {
			return r.activate(c.clone(), "Private", c.load().map_err(|_| INVALID)?.until - 604800);
		}
	}
	if r.current.as_ref().is_some_and(|c| !c.local) {
		return Err(INVALID);
	}
	let c = certificate::private(addr).map_err(|_| INVALID)?;
	let mut next = old.clone();
	let meta = next.tls_state.get_or_insert_default();
	meta.provider = "Private".into();
	meta.renew = c.load().map_err(|_| INVALID)?.until - 604800;
	r.store(&old, next, c)
}
fn external(a: acme::Source, r: &mut Running) -> Check<()> {
	r.activate(a.read().map_err(|_| INVALID)?, "Existing certificate", 0)
}
