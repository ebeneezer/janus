// SPDX-License-Identifier: GPL-3.0-or-later
//! Validate the native mobile identity with the same client pinning policy as the Hive.
use super::{Identity, Result, identity};
use tokio_rustls::{
	TlsAcceptor, TlsConnector,
	rustls::{
		ClientConfig, RootCertStore, ServerConfig,
		pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
		server::WebPkiClientVerifier,
	},
};

#[tokio::test]
async fn client_identity() -> Result<()> {
	let mut device = Identity::new();
	identity::create(&mut device).await?;
	let cert = CertificateDer::from_pem_slice(device["cert.pem"].as_bytes())?;
	let key = PrivateKeyDer::from_pem_slice(device["key.pem"].as_bytes())?;
	let mut pins = RootCertStore::empty();
	pins.add(cert.clone())?;
	let p = || tokio_rustls::rustls::crypto::aws_lc_rs::default_provider().into();
	let verifier = WebPkiClientVerifier::builder_with_provider(pins.into(), p()).build()?;
	let peer = rcgen::generate_simple_self_signed(vec!["localhost".into()])?;
	let mut roots = RootCertStore::empty();
	roots.add(peer.cert.der().clone())?;
	let server = ServerConfig::builder_with_provider(p())
		.with_safe_default_protocol_versions()?
		.with_client_cert_verifier(verifier)
		.with_single_cert(
			vec![peer.cert.der().clone()],
			PrivateKeyDer::try_from(peer.signing_key.serialize_der())?,
		)?;
	let client = ClientConfig::builder_with_provider(p())
		.with_safe_default_protocol_versions()?
		.with_root_certificates(roots)
		.with_client_auth_cert(vec![cert.clone()], key)?;
	let (a, b) = tokio::io::duplex(65536);
	let (x, _) = tokio::try_join!(
		TlsAcceptor::from(std::sync::Arc::new(server)).accept(a),
		TlsConnector::from(std::sync::Arc::new(client)).connect("localhost".try_into()?, b)
	)?;
	assert_eq!(x.get_ref().1.peer_certificates().unwrap(), [cert]);
	Ok(())
}
