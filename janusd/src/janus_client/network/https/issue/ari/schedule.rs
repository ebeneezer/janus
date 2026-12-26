// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use instant_acme::SuggestedWindow;
use std::time::Duration;
use time::OffsetDateTime;

/// Stop querying when the leaf is no longer valid.
pub(super) fn expires(chain: &str) -> Result<i64> {
	let certs = crate::janus_catalog::tls::decode(chain.as_bytes())?;
	super::super::super::certificate::expires(certs.first().ok_or("missing ACME leaf")?)
}

/// Spread renewals across the CA window. A past window signals immediate renewal.
pub(super) fn window(range: SuggestedWindow, delay: Duration, until: i64) -> Result<(i64, i64)> {
	let now = OffsetDateTime::now_utc().unix_timestamp();
	let start = range.start.unix_timestamp();
	let end = range.end.unix_timestamp().min(until);
	if end <= start {
		return Err("invalid ACME renewal window".into());
	}
	let mut bytes = [0; 8];
	aws_lc_rs::rand::fill(&mut bytes).map_err(|_| "no randomness for ARI")?;
	let offset = (u64::from_be_bytes(bytes) % (end - start) as u64) as i64;
	Ok((start + offset, now + delay.as_secs().clamp(60, 86400) as i64))
}

#[test]
fn valid_and_invalid_windows() {
	let now = OffsetDateTime::now_utc();
	let span = SuggestedWindow {
		start: now,
		end: now + Duration::from_secs(30),
	};
	let until = span.end.unix_timestamp();
	let (renew, recheck) = window(span, Duration::ZERO, until).unwrap();
	assert!((now.unix_timestamp()..until).contains(&renew));
	assert!((60..=61).contains(&(recheck - now.unix_timestamp())));
	for end in [now, now - Duration::from_secs(5)] {
		assert!(window(SuggestedWindow { start: now, end }, Duration::ZERO, until).is_err());
	}
}
