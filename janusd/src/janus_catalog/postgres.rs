// SPDX-License-Identifier: GPL-3.0-or-later
//! Encrypted SQL transport shared by every server-side database role.
use super::{Result, secret, tls};
use std::sync::OnceLock;
use tokio_postgres::{Client, Config, config::SslMode};
use tokio_postgres_rustls::MakeRustlsConnect;
use tokio_rustls::rustls::{ClientConfig, RootCertStore, crypto::aws_lc_rs::default_provider};

fn build(pem: &[u8]) -> Result<MakeRustlsConnect> {
	let mut roots = RootCertStore::empty();
	roots.add_parsable_certificates(tls::decode(pem)?);
	if roots.is_empty() {
		return Err("missing PostgreSQL trust anchor".into());
	}
	let config = ClientConfig::builder_with_provider(default_provider().into())
		.with_safe_default_protocol_versions()?
		.with_root_certificates(roots)
		.with_no_client_auth();
	Ok(MakeRustlsConnect::new(config))
}

/// Share the verifier and TLS session cache for the lifetime of the service credentials.
pub(crate) fn connector() -> Result<&'static MakeRustlsConnect> {
	static TLS: OnceLock<MakeRustlsConnect> = OnceLock::new();
	if let Some(tls) = TLS.get() {
		return Ok(tls);
	}
	let ca = match secret::get("postgres-ca.pem")? {
		Some(pem) => pem,
		None => std::fs::read("/etc/ssl/certs/ca-certificates.crt")?,
	};
	let tls = build(&ca)?;
	Ok(TLS.get_or_init(|| tls))
}

/// Bound the whole handshake, including TLS negotiation and authentication.
pub(crate) async fn open(cfg: &Config) -> Result<Client> {
	if cfg.get_ssl_mode() != SslMode::Require {
		return Err("PostgreSQL requires TLS".into());
	}
	let limit = *cfg.get_connect_timeout().ok_or("missing database timeout")?;
	let (db, conn) = tokio::time::timeout(limit, cfg.connect(connector()?.clone())).await??;
	tokio::spawn(async move {
		let _ = conn.await;
	});
	Ok(db)
}

#[cfg(test)]
#[test]
fn reject_missing_ca() {
	for pem in [
		"",
		"unrelated",
		"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----",
	] {
		assert!(build(pem.as_bytes()).is_err());
	}
}
