// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::configuration::Server;
use rcgen::{CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair};

fn outbound() -> Result<String> {
	let pem = String::from_utf8(secret::read("key.pem")?)?;
	let key = KeyPair::from_pem(&pem)?;
	let mut params = CertificateParams::default();
	params.distinguished_name.push(DnType::CommonName, "Janus-replica");
	params.is_ca = IsCa::ExplicitNoCa;
	params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
	params.not_before = time::OffsetDateTime::now_utc() - time::Duration::minutes(5);
	params.not_after = params.not_before + time::Duration::days(3650);
	Ok(params.self_signed(&key)?.pem())
}

pub(super) fn card(c: &Server) -> Result<Card> {
	let address = c.bind.as_deref().ok_or("missing listener")?.parse()?;
	let ca = String::from_utf8(secret::read("ca.pem")?)?;
	let certificate = match &c.outbound_cert {
		Some(pem) => pem.clone(),
		None => outbound()?,
	};
	let card = Card {
		name: c.name.clone(),
		address,
		ca,
		certificate,
	};
	card.validate()?;
	Ok(card)
}

pub(super) fn export() -> Result<()> {
	let file = File::local()?;
	let card = card(&file.cfg)?;
	if file.cfg.outbound_cert.is_none() {
		let mut doc = file.raw.parse::<DocumentMut>()?;
		doc["outbound_cert"] = value(&card.certificate);
		save(&file, doc)?;
	}
	println!("{}", serde_json::to_string(&card)?);
	Ok(())
}
