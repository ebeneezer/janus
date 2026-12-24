// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{
	io::Write,
	process::{Command, Stdio},
};

// Some server credentials lack clientAuth. Never export the private key.
fn outbound() -> Result<String> {
	let mut child = Command::new("/usr/bin/openssl")
		.args([
			"req",
			"-x509",
			"-new",
			"-key",
			"/dev/stdin",
			"-days",
			"3650",
			"-subj",
			"/CN=Janus-replica",
			"-addext",
			"basicConstraints=critical,CA:FALSE",
			"-addext",
			"extendedKeyUsage=clientAuth",
		])
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.spawn()?;
	child
		.stdin
		.take()
		.ok_or("missing pipe")?
		.write_all(&secret::read("key.pem")?)?;
	let out = child.wait_with_output()?;
	if !out.status.success() {
		return Err("replica certificate failed".into());
	}
	Ok(String::from_utf8(out.stdout)?)
}
pub(super) fn export() -> Result<()> {
	let file = File::local()?;
	let c = &file.cfg;
	let address = c.bind.as_deref().ok_or("missing listener")?.parse()?;
	let ca = String::from_utf8(secret::read("ca.pem")?)?;
	if ca.contains("PRIVATE KEY") || !ca.starts_with("-----BEGIN CERTIFICATE-----") {
		return Err("invalid root".into());
	}
	let certificate = match &c.outbound_cert {
		Some(pem) => pem.clone(),
		None => {
			let pem = outbound()?;
			let mut doc = file.raw.parse::<DocumentMut>()?;
			doc["outbound_cert"] = value(&pem);
			save(&file, doc)?;
			pem
		}
	};
	if certificate.contains("PRIVATE KEY") {
		return Err("invalid peer certificate".into());
	}
	println!(
		"{}",
		serde_json::to_string(&Card {
			name: c.name.clone(),
			address,
			ca,
			certificate
		})?
	);
	Ok(())
}
