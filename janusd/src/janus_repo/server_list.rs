// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Error, RepoStore, Server};
use crate::{janus_ident::validate_name, janus_kv::Key};

impl RepoStore {
	/// One page of servers, in stable name order with an exclusive cursor.
	pub async fn servers(&self, after: Option<&str>, limit: u32) -> Result<Vec<Server>, Error> {
		if let Some(name) = after {
			validate_name(name).map_err(Error::InvalidName)?;
		}
		let key = Key::from_parts(&["server"])?;
		let cursor = after.map(|name| Key::from_parts(&["server", name])).transpose()?;
		let entries = self.kv.scan(&key, cursor.as_ref(), limit.clamp(1, 1000)).await?;
		entries
			.into_iter()
			.map(|e| Ok(serde_json::from_slice(&e.value)?))
			.collect()
	}
}
