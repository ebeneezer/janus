// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Identity, Result};
pub(super) async fn create(id: &mut Identity) -> Result<()> {
	let output = tokio::process::Command::new("openssl")
		.args([
			"req",
			"-new",
			"-x509",
			"-newkey",
			"ed25519",
			"-nodes",
			"-days",
			"3650",
			"-subj",
			"/CN=janusd-client",
			"-addext",
			"basicConstraints=critical,CA:FALSE",
			"-addext",
			"extendedKeyUsage=clientAuth",
			"-keyout",
			"-",
			"-out",
			"-",
		])
		.kill_on_drop(true)
		.output()
		.await?;
	if !output.status.success() {
		return Err("cannot generate device identity".into());
	}
	let pair = String::from_utf8(output.stdout)?;
	let start = pair.find("-----BEGIN CERTIFICATE-----").ok_or("missing certificate")?;
	let (key, cert) = pair.split_at(start);
	id.insert("cert.pem".into(), cert.into());
	id.insert("key.pem".into(), key.into());
	Ok(())
}
