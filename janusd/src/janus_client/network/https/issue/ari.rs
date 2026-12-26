// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Account, Result, restore};
use instant_acme::{CertificateIdentifier, Error, Identifier, NewOrder, Order};
mod schedule;

fn identifier(chain: &str) -> Option<CertificateIdentifier<'static>> {
	let certs = crate::janus_catalog::tls::decode(chain.as_bytes()).ok()?;
	Some(CertificateIdentifier::try_from(certs.first()?).ok()?.into_owned())
}

/// Retry without replaces only when ARI is unavailable or the predecessor was already replaced.
pub(super) async fn order(ca: &Account, host: &str, old: Option<&str>) -> Result<Order> {
	if !crate::janus_catalog::transport::contact::valid(host) {
		return Err("invalid ACME hostname".into());
	}
	let names = [Identifier::Dns(host.into())];
	if let Some(id) = old.and_then(identifier) {
		match ca.new_order(&NewOrder::new(&names).replaces(id)).await {
			Err(Error::Unsupported(_)) => {}
			Err(Error::Api(err)) if err.r#type.as_deref() == Some("urn:ietf:params:acme:error:alreadyReplaced") => {}
			result => return Ok(result?),
		}
	}
	Ok(ca.new_order(&NewOrder::new(&names)).await?)
}

/// Fetch revised ARI dates for the current unexpired certificate.
pub(in super::super) async fn refresh(directory: &str, account: &str, chain: &str) -> Result<Option<(i64, i64)>> {
	dates(&restore(directory, account).await?, chain).await
}

/// Return None for issuers without ARI or certificates without an authority key identifier.
pub(super) async fn dates(ca: &Account, chain: &str) -> Result<Option<(i64, i64)>> {
	let Some(id) = identifier(chain) else { return Ok(None) };
	let until = schedule::expires(chain)?;
	match ca.renewal_info(&id).await {
		Ok((info, delay)) => Ok(Some(schedule::window(info.suggested_window, delay, until)?)),
		Err(Error::Unsupported(_)) => Ok(None),
		Err(e) => Err(e.into()),
	}
}
