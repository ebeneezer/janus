// SPDX-License-Identifier: GPL-3.0-or-later
//! Create the device identity in process. Only a public certificate leaves the client.
use super::{Identity, Result};
use rcgen::{CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair, PKCS_ED25519};
use time::{Duration, OffsetDateTime};

pub(super) fn create(id: &mut Identity) -> Result<()> {
	let key = KeyPair::generate_for(&PKCS_ED25519)?;
	let mut params = CertificateParams::default();
	params.distinguished_name.push(DnType::CommonName, "janusd-client");
	params.is_ca = IsCa::ExplicitNoCa;
	params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
	let now = OffsetDateTime::now_utc();
	params.not_before = now - Duration::minutes(5);
	params.not_after = now + Duration::days(3650);
	id.insert("cert.pem".into(), params.self_signed(&key)?.pem());
	id.insert("key.pem".into(), key.serialize_pem());
	Ok(())
}
