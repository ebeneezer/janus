// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

impl Broker {
	/// Serialize decisions, expiry and publication. Never retain the lock across I/O.
	pub(super) fn edit<T>(&self, op: impl FnOnce(&mut Book) -> T) -> Result<T, Code> {
		let mut guard = self.book.lock().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		let book = guard.as_mut().ok_or(Code::GONE)?;
		let prior = book.next();
		book.prune(Instant::now());
		let value = op(book);
		if prior != book.next() {
			self.changed.notify_one()
		}
		let own: Snapshot = book
			.local
			.iter()
			.filter(|t| t.answer.is_none())
			.map(|t| (t.prompt.clone(), t.end))
			.collect();
		let mut prompts = vec![];
		for (p, _) in own.iter().chain(book.copies.values().flatten()) {
			if prompts.iter().all(|q: &Prompt| q.id != p.id) {
				prompts.push(p.clone())
			}
			if prompts.len() == LIMIT {
				break;
			}
		}
		self.own.send_if_modified(|old| {
			if old.as_ref() == Some(&own) {
				return false;
			}
			*old = Some(own);
			true
		});
		feed::browsers(prompts);
		Ok(value)
	}
	/// Reject server certificates on client-only endpoints.
	pub(super) fn name(&self, c: &Counter) -> Result<&str, Code> {
		if c.2 {
			return Err(Code::FORBIDDEN);
		}
		self.clients.get(&c.1).map(String::as_str).ok_or(Code::FORBIDDEN)
	}
}
