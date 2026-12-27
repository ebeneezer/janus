// SPDX-License-Identifier: GPL-3.0-or-later
//! Hold only import IDs and outcomes, never images, invitations or browser secrets.
use super::{Code, Duration, FAILED};
use std::{
	collections::BTreeMap,
	sync::{Arc, Mutex},
	time::Instant,
};
pub(super) type Outcome = Result<String, Code>;
type Entries = BTreeMap<u128, (Instant, Outcome)>;
const TTL: Duration = Duration::from_secs(120);

#[derive(Clone, Default)]
pub(in super::super) struct Receipts(Arc<Mutex<Entries>>);

impl Receipts {
	pub(super) fn status(&self, id: u128) -> Outcome {
		let entries = self.0.lock().map_err(|_| FAILED)?;
		let (_, code) = entries
			.get(&id)
			.filter(|(at, _)| at.elapsed() < TTL)
			.ok_or(Code::NOT_FOUND)?;
		code.clone()
	}

	pub(super) fn begin(&self, id: u128) -> Result<impl FnOnce(Outcome) + Send + 'static, Code> {
		let log = self.clone();
		let mut entries = self.0.lock().map_err(|_| FAILED)?;
		entries.retain(|_, (at, _)| at.elapsed() < TTL);
		if entries.contains_key(&id) {
			return Err(Code::CONFLICT);
		}
		if entries.len() >= 64 {
			return Err(Code::TOO_MANY_REQUESTS);
		}
		let start = Instant::now();
		entries.insert(id, (start, Err(Code::ACCEPTED)));
		Ok(move |code| {
			if let Ok(mut entries) = log.0.lock()
				&& let Some((at, status)) = entries.get_mut(&id)
				&& *at == start
			{
				*status = code;
			}
		})
	}
}

#[cfg(test)]
mod tests;
