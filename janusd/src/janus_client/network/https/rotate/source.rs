// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn select(addr: SocketAddr, managed: bool) -> Result<Certificate> {
	let cfg = file::load()?;
	if let Some(a) = &cfg.acme {
		return a.read();
	}
	if let Some(pair) = &cfg.https
		&& !pair.local
	{
		return Ok(pair.clone());
	}
	let mut next = cfg.clone();
	let pair = if let Some(source) = acme::detect(addr) {
		let tls = source.read()?;
		next.acme = Some(source);
		next.https = None;
		tls
	} else {
		if managed {
			return Err("missing managed HTTPS source".into());
		}
		if let Some(pair) = &cfg.https
			&& !certificate::needs_renewal(pair)?
		{
			return Ok(pair.clone());
		}
		let tls = certificate::private(addr)?;
		next.https = Some(tls.clone());
		tls
	};
	pair.load()?;
	file::store(&cfg, &next)?;
	Ok(pair)
}
