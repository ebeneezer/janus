// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Result, RetryPolicy, cloudflare, listener};
use instant_acme::{AuthorizationStatus, ChallengeType, Identifier, Order, OrderStatus};

/// Prove exactly the name requested, including when the CA reuses a valid authorization.
pub(super) async fn prove(order: &mut Order, host: &str, dns: Option<(&str, &str)>) -> Result<()> {
	if order.state().authorizations.len() != 1 {
		return Err("expected one ACME authorization".into());
	}
	let mut stream = order.authorizations();
	let mut auth = stream.next().await.ok_or("no ACME authorization")??;
	if auth.wildcard || auth.identifier().identifier != &Identifier::Dns(host.into()) {
		return Err("wrong ACME identifier".into());
	}
	let mut server = None;
	let mut record = None;
	match auth.status {
		AuthorizationStatus::Valid => {}
		AuthorizationStatus::Pending => {
			let kind = if dns.is_some() {
				ChallengeType::Dns01
			} else {
				ChallengeType::Http01
			};
			let mut challenge = auth.challenge(kind).ok_or("challenge not available")?;
			let value = challenge.key_authorization();
			if let Some((zone, token)) = dns {
				record = Some(cloudflare::present(host, zone, token, value.dns_value()).await?);
			} else {
				server = Some(listener::serve(&challenge.token, value.as_str()).await?);
			}
			challenge.set_ready().await?;
		}
		_ => return Err("authorization refused".into()),
	}
	let status = order
		.poll_ready(&RetryPolicy::new().timeout(Duration::from_secs(120)))
		.await;
	drop(server);
	if let Some(cleanup) = record {
		cleanup.finish().await;
	}
	if status? != OrderStatus::Ready {
		return Err("ACME validation failed".into());
	}
	Ok(())
}
