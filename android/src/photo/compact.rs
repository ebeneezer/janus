// SPDX-License-Identifier: GPL-3.0-or-later
//! Reconstruct the ordinary ticket before the existing issuer and TLS checks.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use std::net::{IpAddr, SocketAddr};
#[path = "compact/certificate.rs"]
mod certificate;

#[derive(serde::Serialize)]
struct Ticket<'a> {
	server: &'a str,
	addr: SocketAddr,
	#[serde(skip_serializing_if = "Option::is_none")]
	host: Option<&'a str>,
	ca: String,
	code: String,
}

fn field<'a>(data: &mut &'a [u8]) -> Option<&'a str> {
	let n = usize::from(*data.split_off_first()?);
	std::str::from_utf8(data.split_off(..n)?).ok()
}

/// The browser and server render the same fields in network byte order.
pub(super) fn unpack(bytes: &[u8]) -> Option<String> {
	if bytes.len() > 2953 {
		return None;
	}
	let mut data = bytes.strip_prefix(b"JQR1")?;
	let server = field(&mut data)?;
	if server.is_empty() || server.len() > 128 || server.contains('/') {
		return None;
	}
	let domain = field(&mut data)?;
	let host = (!domain.is_empty()).then_some(domain);
	let ip = match *data.split_off_first()? {
		4 => IpAddr::from(<[u8; 4]>::try_from(data.split_off(..4)?).ok()?),
		6 => IpAddr::from(<[u8; 16]>::try_from(data.split_off(..16)?).ok()?),
		_ => return None,
	};
	let port = u16::from_be_bytes(data.split_off(..2)?.try_into().ok()?);
	if port == 0 || ip.is_unspecified() || ip.is_multicast() {
		return None;
	}
	let addr = SocketAddr::new(ip, port);
	let code = B64.encode(data.split_off(..32)?);
	let ca = certificate::pem(data)?;
	let ticket = Ticket {
		server,
		addr,
		host,
		ca,
		code,
	};
	Some(B64.encode(serde_json::to_vec(&ticket).ok()?))
}

#[cfg(test)]
#[path = "compact/tests.rs"]
mod tests;
