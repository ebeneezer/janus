// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BoxError, Instant, Sessions, file};
use aws_lc_rs::constant_time::verify_slices_are_equal;
use axum::http::StatusCode as Code;
use std::time::Duration;
pub(super) const PATH: &str = "/api/client/first";
pub(super) struct Grant {
	pub code: String,
	pub origin: String,
	pub created: Instant,
}
impl Grant {
	pub fn valid(&self, code: &str, origin: &str) -> bool {
		self.created.elapsed() < Duration::from_secs(600)
			&& origin == self.origin
			&& verify_slices_are_equal(self.code.as_bytes(), code.as_bytes()).is_ok()
	}
}

impl Sessions {
	pub(super) fn initial(&self, origin: String) -> Result<String, BoxError> {
		let mut slot = self.first.lock().map_err(|_| "busy")?;
		let cfg = file::load()?;
		if cfg.paired || cfg.servers.is_empty() {
			return Err("first browser unavailable".into());
		}
		let code = super::super::change::revision()?;
		*slot = Some(Grant {
			origin,
			code: code.clone(),
			created: Instant::now(),
		});
		Ok(code)
	}
	pub(super) fn paired(&self, proof: Option<(&str, &str)>) -> Result<(), Code> {
		let busy = Code::SERVICE_UNAVAILABLE;
		let mut slot = self.first.lock().map_err(|_| busy)?;
		if let Some((token, origin)) = proof
			&& !slot.as_ref().is_some_and(|g| g.valid(token, origin))
		{
			return Err(Code::UNAUTHORIZED);
		}
		let old = file::load().map_err(|_| busy)?;
		if old.servers.is_empty() || old.paired && proof.is_some() {
			return Err(Code::UNAUTHORIZED);
		}
		if !old.paired {
			let mut next = old.clone();
			next.paired = true;
			file::store(&old, &next).map_err(|_| busy)?;
		}
		*slot = None;
		Ok(())
	}
}

#[test]
fn bound_and_expiring() {
	let host = "https://127.0.0.1:8420";
	let mut g = Grant {
		code: "secret".into(),
		origin: host.into(),
		created: Instant::now(),
	};
	assert!(g.valid("secret", host));
	assert!(!g.valid("secret", "https://localhost:8420"));
	g.created -= Duration::from_secs(600);
	assert!(!g.valid("secret", host));
}
