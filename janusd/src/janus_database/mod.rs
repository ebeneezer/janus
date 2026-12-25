// SPDX-License-Identifier: GPL-3.0-or-later
//! Establish the selected backend before accepting traffic or applying a change.
#[cfg(test)]
mod checks;
pub(crate) mod portable;
mod postgres;
#[cfg(test)]
pub(crate) mod test;
use crate::configuration::{Backend, Database, Server};
type Result<T> = std::result::Result<T, crate::BoxError>;

/// Hold during the final idle check and activation of a different database.
pub(crate) static CHANGE: tokio::sync::RwLock<()> = tokio::sync::RwLock::const_new(());

pub(crate) async fn setup(d: &Database) -> Result<()> {
	d.validate()?;
	if d.portable() {
		return tokio::time::timeout(std::time::Duration::from_secs(20), portable::prepare(d)).await?;
	}
	if let Some(Backend::Postgresql) = d.backend {
		tokio::time::timeout(std::time::Duration::from_secs(20), postgres::prepare(d)).await??;
	}
	Ok(())
}

pub(crate) async fn idle(c: &Server) -> Result<bool> {
	match c.database.backend {
		Some(Backend::Postgresql) => postgres::idle(c).await,
		Some(_) => crate::janus_hive::portable_idle(c).await,
		None => Ok(true),
	}
}

pub(crate) async fn prepare(old: Option<&Server>, c: &Server) -> Result<()> {
	crate::janus_runtime::check(c)?;
	if old.is_none_or(|v| v.database != c.database) {
		setup(&c.database).await?;
		if c.database.backend.is_some() {
			crate::janus_hive::recover(c).await?;
		}
	}
	Ok(())
}
