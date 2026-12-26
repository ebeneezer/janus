// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod order;
const INTERVAL: i64 = 21600;
pub(super) async fn run(mut old: file::Client, s: Settings, r: &mut Running) -> Check<()> {
	let ca = s.ca();
	if old
		.tls_state
		.as_ref()
		.is_none_or(|m| m.directory != ca || m.account.is_empty())
	{
		let account = issue::register(ca)
			.await
			.map_err(|_| "ACME registration failed. Check directory URL and trust.")?;
		let mut next = old.clone();
		let meta = next.tls_state.get_or_insert_default();
		meta.directory = ca.into();
		meta.account = account;
		file::store(&old, &next).map_err(|_| SAVE)?;
		old = next;
	}
	let mut next = old.clone();
	let meta = next.tls_state.as_mut().unwrap();
	let previous = old
		.https
		.as_ref()
		.filter(|v| !v.local && v.name == s.host && meta.issuer == ca);
	if let Some(c) = previous
		&& meta.renew > now()
		&& c.load().is_ok()
	{
		if meta.check <= now() {
			meta.check = now() + INTERVAL;
			if let Ok(Some((at, check))) = issue::refresh(ca, &meta.account, &c.chain).await {
				meta.renew = at;
				meta.check = check;
			}
		}
		if meta.renew > now() {
			return r.store(&old, next, c.clone());
		}
	}
	let cert = order::issue(&s, meta, previous).await?;
	r.store(&old, next, cert)
}
