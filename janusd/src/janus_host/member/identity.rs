// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, devices, tls};
pub(super) fn identity(pem: &str) -> Result<String> {
	if pem.len() > 4096
		|| !pem.starts_with("-----BEGIN CERTIFICATE-----")
		|| !pem.trim().ends_with("-----END CERTIFICATE-----")
		|| pem.matches("-----BEGIN").count() != 1
	{
		return Err("invalid identity".into());
	}
	let certs = tls::decode(pem.as_bytes())?;
	Ok(devices::fingerprint(certs.first().ok_or("missing certificate")?))
}
