// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Endpoint, ServerName};
use tokio_rustls::rustls::pki_types::CertificateDer;

pub(super) fn matches(leaf: &CertificateDer<'_>, name: &str) -> bool {
	let Ok(id) = ServerName::try_from(name) else {
		return false;
	};
	webpki::EndEntityCert::try_from(leaf).is_ok_and(|cert| cert.verify_is_valid_for_subject_name(&id).is_ok())
}

impl Endpoint {
	pub(super) fn covers(&self, name: &str) -> bool {
		self.name.eq_ignore_ascii_case(name) || matches(&self.leaf, name)
	}
}
