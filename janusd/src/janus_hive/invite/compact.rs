// SPDX-License-Identifier: GPL-3.0-or-later
//! Encode only the displayed QR. Preserve the existing installer and join protocol.
use super::{B64, Engine, Ticket};
use base64::engine::general_purpose::STANDARD;
use std::net::SocketAddr;

/// JQR1 keeps every field, including the full DER trust anchor.
/// If a credential contains a bundle, retain the original invitation unchanged.
pub(super) fn pack(t: &Ticket) -> Option<Vec<u8>> {
	let mut bytes = b"JQR1".to_vec();
	for field in [t.server.as_str(), t.host.as_deref().unwrap_or_default()] {
		bytes.push(field.len().try_into().ok()?);
		bytes.extend_from_slice(field.as_bytes());
	}
	match t.addr {
		SocketAddr::V4(a) => {
			bytes.push(4);
			bytes.extend(a.ip().octets());
		}
		SocketAddr::V6(a) if a.scope_id() == 0 && a.flowinfo() == 0 => {
			bytes.push(6);
			bytes.extend(a.ip().octets());
		}
		_ => return None,
	}
	bytes.extend(t.addr.port().to_be_bytes());
	let code: [u8; 32] = B64.decode(&t.code).ok()?.try_into().ok()?;
	bytes.extend(code);
	let body = t
		.ca
		.trim()
		.strip_prefix("-----BEGIN CERTIFICATE-----")?
		.strip_suffix("-----END CERTIFICATE-----")?;
	let der = STANDARD
		.decode(body.split_ascii_whitespace().collect::<String>())
		.ok()?;
	if der.is_empty() {
		return None;
	}
	bytes.extend(der);
	(bytes.len() <= 2953).then_some(bytes)
}

#[cfg(test)]
mod tests;
