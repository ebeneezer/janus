// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn issue(s: &Settings, m: &mut policy::Record, prev: Option<&Certificate>) -> Check<Certificate> {
	let ca = s.ca();
	let dns = (!s.zone.is_empty()).then_some((s.zone.as_str(), s.token.as_str()));
	let prior = prev.map(|c| c.chain.as_str());
	let (c, dates) = issue::obtain(&s.host, ca, &m.account, dns, prior).await.map_err(|_| {
		if dns.is_some() {
			"ACME issuance failed. Check DNS permissions, propagation and CA trust."
		} else {
			"ACME issuance failed. Check DNS, port 80 access and CA trust."
		}
	})?;
	m.issuer = ca.into();
	m.provider = if s.mode == Mode::Custom {
		"Custom ACME"
	} else {
		"Let's Encrypt"
	}
	.into();
	let until = c.load().map_err(|_| INVALID)?.until;
	(m.renew, m.check) = dates.unwrap_or_else(|| (now() + (until - now()) * 2 / 3, now() + INTERVAL));
	Ok(c)
}
