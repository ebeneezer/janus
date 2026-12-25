// SPDX-License-Identifier: GPL-3.0-or-later
//! Android has no OpenSSL command. Use the same type of client-only identity.
use super::{Identity, Result};
use rcgen::{CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair, PKCS_ED25519};
use std::time::{Duration, SystemTime};

pub(super) async fn create(id: &mut Identity) -> Result<()> {
	let pair = KeyPair::generate_for(&PKCS_ED25519)?;
	let now = SystemTime::now();
	let mut params = CertificateParams::default();
	let mut dn = DistinguishedName::new();
	dn.push(DnType::CommonName, "janusd-client");
	params.distinguished_name = dn;
	params.not_before = (now - Duration::from_secs(300)).into();
	params.not_after = (now + Duration::from_secs(3650 * 86400)).into();
	params.is_ca = IsCa::ExplicitNoCa;
	params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
	id.insert("cert.pem".into(), params.self_signed(&pair)?.pem());
	id.insert("key.pem".into(), pair.serialize_pem());
	Ok(())
}
