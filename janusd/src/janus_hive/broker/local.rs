// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

impl Book {
	/// Remove expired decisions and remote notices before each operation.
	pub(super) fn prune(&mut self, now: Instant) {
		self.local.retain(|t| t.end > now);
		for rows in self.copies.values_mut() {
			rows.retain(|(_, end)| *end > now);
		}
	}
	/// Schedule only the earliest pending expiry.
	pub(super) fn next(&self) -> Option<Instant> {
		self
			.local
			.iter()
			.map(|t| t.end)
			.chain(self.copies.values().flatten().map(|r| r.1))
			.min()
	}
	/// Only the enrolled requester may read a decision. Lost replies are repeatable.
	pub(super) fn result(&self, id: &str, device: &str) -> &'static str {
		match self
			.local
			.iter()
			.find(|t| t.prompt.id == id && t.creator == device)
			.map(|t| t.answer)
		{
			Some(None) => "pending",
			Some(Some(true)) => "allow",
			_ => "deny",
		}
	}
	/// Only an undecided ticket on this server accepts a vote.
	pub(super) fn decide(&mut self, id: &str, allow: bool) -> bool {
		let Some(t) = self.local.iter_mut().find(|t| t.prompt.id == id && t.answer.is_none()) else {
			return false;
		};
		t.answer = Some(allow);
		true
	}
	/// Keep completed results bounded independently of the live prompt budget.
	pub(super) fn insert(&mut self, prompt: Prompt, creator: String) -> bool {
		if self.local.len() >= 128
			|| self.local.iter().filter(|t| t.answer.is_none()).count() >= LIMIT
			|| self.local.iter().any(|t| t.prompt.id == prompt.id)
		{
			return false;
		}
		self.local.push(Ticket {
			prompt,
			creator,
			end: Instant::now() + TTL,
			answer: None,
		});
		true
	}
}
