// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, backend::Backend, definitions, forms, portable, preferences};

/// One authenticated state request uses exactly one backend.
pub(super) enum Session {
	Postgres(tokio_postgres::Client),
	Portable(crate::janus_database::portable::Lease),
}
impl Session {
	/// Dispatch a request on the authenticated device's session.
	pub async fn handle(&mut self, store: &Backend, id: &str, op: Call) -> Result<Value> {
		let h = store.name.as_str();
		match op {
			Call::Preferences | Call::Update { .. } | Call::Replicate { .. } => match self {
				Self::Postgres(db) => preferences::handle(db, h, id, op).await,
				Self::Portable(db) => portable::preferences::handle(db, h, id, op).await,
			},
			Call::Draft | Call::StoreDraft { .. } => forms::handle(self, store, id, op).await,
			_ => definitions::handle(self, h, id, op).await,
		}
	}
}
