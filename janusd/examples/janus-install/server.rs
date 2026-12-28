// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use aws_lc_rs::{digest, rand};
use std::{fmt::Write, net::IpAddr};
mod credentials;
use janusd::janus_ident as ident;
mod prompt;
mod settings;

/// Use the same name rules as the daemon.
pub(super) fn validate(name: &str) -> Result<()> {
	ident::validate_name(name).map_err(|_| "Use 1–128 bytes without a slash for the Hive server name.".into())
}

pub(super) fn check_endpoint(db: Option<&str>) -> Result<()> {
	if db.is_some_and(|s| !settings::valid(s)) {
		return Err("Use host:port, [IPv6]:port or /socket:port.".into());
	}
	Ok(())
}

/// Read a service password from a local terminal.
pub(super) use prompt::password;

fn hex(bytes: &[u8]) -> Result<String> {
	let mut value = String::with_capacity(bytes.len() * 2);
	for byte in bytes {
		write!(value, "{byte:02x}")?;
	}
	Ok(value)
}

/// Create only a fresh server identity. The running service owns enrollment.
pub(super) fn prepare(
	name: &str,
	ip: IpAddr,
	alpine: bool,
	gid: u32,
	endpoint: Option<&str>,
	password: Option<&str>,
) -> Result<String> {
	validate(name)?;
	let password = password.filter(|s| !s.is_empty());
	let raw = settings::render(name, ip, endpoint, password)?;
	let pair = rcgen::generate_simple_self_signed(vec![ip.to_string()])?;
	let fingerprint = digest::digest(&digest::SHA256, pair.cert.der().as_ref());
	let cert = pair.cert.pem();
	let mut bundle = serde_json::json!({"ca.pem":cert,"cert.pem":cert,"key.pem":pair.signing_key.serialize_pem()});
	if let Some(pass) = password {
		bundle["database"] = pass.into();
	}
	let mut random = [0u8; 32];
	rand::fill(&mut random).map_err(|_| "Borg passphrase generation failed")?;
	credentials::install(&serde_json::to_vec(&bundle)?, hex(&random)?.as_bytes(), alpine, gid)?;
	println!("Server certificate SHA-256  {}", hex(fingerprint.as_ref())?);
	Ok(raw)
}
