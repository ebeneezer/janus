// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::symbol;
use axum::body::Bytes;
use std::sync::OnceLock;

/// At most one rendered QR per live founding invitation.
pub(crate) struct View {
	ticket: Vec<u8>,
	html: OnceLock<Option<Bytes>>,
}
impl View {
	pub(crate) fn new(ticket: Vec<u8>) -> Self {
		Self {
			ticket,
			html: OnceLock::new(),
		}
	}

	pub(crate) fn render(&self) -> Option<Bytes> {
		self
			.html
			.get_or_init(|| symbol::page(&self.ticket, 600).map(Bytes::from))
			.clone()
	}
}
