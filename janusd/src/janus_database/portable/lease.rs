// SPDX-License-Identifier: GPL-3.0-or-later
//! Dropping a raw MySQL stream closes TCP or the socket without COM_QUIT.
//! The server counts that as an aborted connection even after a commit.
use super::{Connection, Db, Result};
use std::ops::{Deref, DerefMut};

pub(crate) struct Lease(Option<Db>);
impl Lease {
	pub(super) fn new(db: Db) -> Self {
		Self(Some(db))
	}
	pub(super) async fn close(mut self) -> Result<()> {
		if let Some(c) = self.0.take() {
			c.close().await?;
		}
		Ok(())
	}
}
impl Deref for Lease {
	type Target = Db;
	fn deref(&self) -> &Db {
		self.0.as_ref().expect("live database lease")
	}
}
impl DerefMut for Lease {
	fn deref_mut(&mut self) -> &mut Db {
		self.0.as_mut().expect("live database lease")
	}
}
async fn quit(mut c: Db) -> Result<()> {
	// Consume pending results, including a rollback queued by transaction drop.
	c.flush().await?;
	c.close().await?;
	Ok(())
}

impl Drop for Lease {
	fn drop(&mut self) {
		if let Some(c) = self.0.take()
			&& c.backend_name() != "SQLite"
			&& let Ok(rt) = tokio::runtime::Handle::try_current()
		{
			#[cfg(test)]
			let pending = crate::janus_database::test::CLOSING.subscribe();
			rt.spawn(async move {
				#[cfg(test)]
				let _pending = pending;
				let duration = std::time::Duration::from_secs(3);
				if !matches!(tokio::time::timeout(duration, quit(c)).await, Ok(Ok(()))) {
					tracing::debug!("database session ended before quit");
				}
			});
		}
	}
}
