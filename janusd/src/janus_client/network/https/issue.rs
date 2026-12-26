// SPDX-License-Identifier: GPL-3.0-or-later
//! Native ACME for the browser identity only.
use super::{Certificate, Result};
use instant_acme::{Account, NewAccount, RetryPolicy};
use std::time::Duration;

mod ari;
mod challenge;
mod cloudflare;
mod listener;
#[cfg(test)]
mod tests;
mod transport;

pub(super) use ari::refresh;

/// Register once after explicit provider agreement. Save before attempting the first order.
pub(super) async fn register(directory: &str) -> Result<String> {
	let new = NewAccount {
		contact: &[],
		terms_of_service_agreed: true,
		only_return_existing: false,
	};
	let (_, credentials) = transport::builder()?.create(&new, directory.into(), None).await?;
	Ok(serde_json::to_string(&credentials)?)
}

async fn restore(directory: &str, account: &str) -> Result<Account> {
	let saved: serde_json::Value = serde_json::from_str(account)?;
	if saved["directory"].as_str() != Some(directory) {
		return Err("ACME account directory mismatch".into());
	}
	Ok(transport::builder()?
		.from_credentials(serde_json::from_value(saved)?)
		.await?)
}

/// Return a fresh key, certificate chain and optional ARI (renewal, next query) Unix dates.
pub(super) async fn obtain(
	host: &str,
	directory: &str,
	account: &str,
	dns: Option<(&str, &str)>,
	old: Option<&str>,
) -> Result<(Certificate, Option<(i64, i64)>)> {
	let ca = restore(directory, account).await?;
	let mut order = ari::order(&ca, host, old).await?;
	challenge::prove(&mut order, host, dns).await?;
	let key = order.finalize().await?;
	let chain = order
		.poll_certificate(&RetryPolicy::new().timeout(Duration::from_secs(120)))
		.await?;
	let cert = Certificate {
		name: host.into(),
		chain,
		key,
		local: false,
	};
	cert.load()?;
	let dates = ari::dates(&ca, &cert.chain).await.unwrap_or_default();
	Ok((cert, dates))
}
