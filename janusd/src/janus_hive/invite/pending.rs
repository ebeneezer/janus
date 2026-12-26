// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Result};
use std::{sync::Mutex, time::Instant};
use tokio_rustls::TlsAcceptor;

struct Pending {
	code: String,
	end: Instant,
	tls: TlsAcceptor,
	initial: Option<String>,
}
static CURRENT: Mutex<Option<Pending>> = Mutex::new(None);

pub(super) fn set(code: String, tls: TlsAcceptor, initial: Option<String>) {
	*CURRENT.lock().unwrap() = Some(Pending {
		code,
		end: Instant::now() + Duration::from_secs(600),
		tls,
		initial,
	});
}

/// Founding ends on reload. Every new exclusion also retires ordinary invitations.
pub(crate) fn invalidate(excluded: bool) {
	let mut current = CURRENT.lock().unwrap();
	if excluded || current.as_ref().is_some_and(|p| p.initial.is_some()) {
		*current = None;
	}
}

/// Allow the isolated enrollment handshake only within the invitation lifetime.
pub(crate) fn gate() -> Option<TlsAcceptor> {
	let mut p = CURRENT.lock().ok()?;
	if p.as_ref()?.end <= Instant::now() {
		*p = None;
	}
	p.as_ref().map(|p| p.tls.clone())
}

pub(super) fn check(code: &str, consume: bool) -> Result<Option<String>> {
	let mut lock = CURRENT.lock().unwrap();
	let p = lock.as_ref().ok_or("no invitation")?;
	if p.end <= Instant::now()
		|| aws_lc_rs::constant_time::verify_slices_are_equal(p.code.as_bytes(), code.as_bytes()).is_err()
	{
		return Err("invalid invitation".into());
	}
	Ok(if consume {
		lock.take().and_then(|p| p.initial)
	} else {
		None
	})
}

#[cfg(test)]
mod tests;
