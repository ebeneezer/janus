// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::{BoxError, janus_catalog::tls, janus_client::file::Identity, janus_hive::invite::Ticket};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn preview(key: String) -> Result<Value, BoxError> {
	let ticket = Ticket::parse(&key)?;
	janusd::janus_ident::validate_name(&ticket.server)?;
	if URL_SAFE_NO_PAD.decode(&ticket.code)?.len() != 32 || ticket.addr.port() == 0 {
		return Err("invalid ticket".into());
	}
	let ca = Identity::from([("ca.pem".into(), ticket.ca)]);
	tls::connect(&ca, false)?;
	Ok(json!({"key":key,"server":ticket.server,"address":ticket.addr}))
}
