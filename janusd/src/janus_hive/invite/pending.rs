// SPDX-License-Identifier: GPL-3.0-or-later
use super::View;
use super::{Duration, Result};
use std::{
	sync::{Arc, Mutex},
	time::Instant,
};
type First = (String, Arc<View>);
use tokio_rustls::TlsAcceptor;

struct Pending {
	code: String,
	end: Instant,
	tls: TlsAcceptor,
	initial: Option<First>,
}
static CURRENT: Mutex<Option<Pending>> = Mutex::new(None);

pub(super) fn set(code: String, tls: TlsAcceptor, initial: Option<First>) {
	*CURRENT.lock().unwrap() = Some(Pending {
		code,
		end: Instant::now() + Duration::from_secs(600),
		tls,
		initial,
	});
}

/// A changed setup ends founding. Returning to zero peers also clears ordinary grants.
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
		lock.take().and_then(|p| p.initial.map(|i| i.0))
	} else {
		None
	})
}

/// A settings replacement or expiry retires its founding page.
pub(crate) fn visible(raw: &str) -> Option<Arc<View>> {
	let lock = CURRENT.lock().ok()?;
	let p = lock.as_ref()?;
	let (settings, view) = p.initial.as_ref()?;
	(settings == raw && p.end > Instant::now()).then(|| view.clone())
}

#[cfg(test)]
mod tests;
