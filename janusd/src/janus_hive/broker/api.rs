// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// The target machine is derived from mTLS.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Origin {
	peer: IpAddr,
}

/// The full random handle, never the display code.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
	id: String,
}

/// Issue a new browser prompt for an enrolled client.
pub(super) async fn request(
	State(b): State<Shared>,
	ConnectInfo(c): ConnectInfo<Counter>,
	Json(q): Json<Origin>,
) -> Result<Json<Prompt>, Code> {
	let name = b.name(&c)?;
	if q.peer.is_unspecified() || q.peer.is_multicast() {
		return Err(Code::BAD_REQUEST);
	}
	let client = if name.len() <= 80 && name.chars().all(|s| s.is_alphanumeric() || " ._-".contains(s)) {
		name.to_string()
	} else {
		format!("device-{}", &c.1[..24])
	};
	let mut bytes = [0; 16];
	aws_lc_rs::rand::fill(&mut bytes).map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let id = format!("{:032x}", u128::from_be_bytes(bytes));
	let p = Prompt {
		code: id[..6].to_owned(),
		id,
		client,
		peer: q.peer.to_string(),
	};
	if !b.edit(|book| book.insert(p.clone(), c.1))? {
		return Err(Code::TOO_MANY_REQUESTS);
	}
	Ok(Json(p))
}

/// Return a repeatable answer to the requesting certificate.
pub(super) async fn result(
	State(b): State<Shared>,
	ConnectInfo(c): ConnectInfo<Counter>,
	Json(q): Json<Query>,
) -> Result<Json<&'static str>, Code> {
	b.name(&c)?;
	b.edit(|book| Json(book.result(&q.id, &c.1)))
}
