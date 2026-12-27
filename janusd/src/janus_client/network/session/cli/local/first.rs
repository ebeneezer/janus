// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) async fn page(auth: &Sessions, mut live: https::Live, port: u16) -> Result<String, BoxError> {
	let ready = live.wait_for(|v| v.as_ref().is_some_and(|tls| !tls.temporary)).await?;
	let tls = ready.as_ref().ok_or("no HTTPS identity")?;
	let origin = super::origin(&tls.name, port);
	let code = auth.initial(origin.clone())?;
	Ok(format!(
		"{}|{origin}/#first={code}",
		tls.root.as_deref().unwrap_or_default()
	))
}
