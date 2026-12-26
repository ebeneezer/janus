// SPDX-License-Identifier: GPL-3.0-or-later
use super::{B64, Engine, Result, Ticket};
use crate::janus_catalog::transport::contact::valid;
impl Ticket {
	pub fn parse(key: &str) -> Result<Self> {
		let t: Self = serde_json::from_slice(&B64.decode(key.trim())?)?;
		if t.host.as_deref().is_some_and(|s| !valid(s))
			|| t.addr.port() == 0
			|| t.addr.ip().is_unspecified()
			|| t.addr.ip().is_multicast()
			|| B64.decode(&t.code)?.len() != 32
		{
			return Err("invalid invitation contact".into());
		}
		janusd::janus_ident::validate_name(&t.server)?;
		Ok(t)
	}
}
