// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::configuration::Server;
impl Card {
	pub(super) fn validate(&self) -> Result<()> {
		janusd::janus_ident::validate_name(&self.name)?;
		let addr = self.address;
		if addr.port() == 0 || addr.ip().is_unspecified() || addr.ip().is_multicast() {
			return Err("invalid server address".into());
		}
		for pem in [&self.ca, &self.certificate] {
			if !pem.starts_with("-----BEGIN CERTIFICATE-----")
				|| !pem.trim().ends_with("-----END CERTIFICATE-----")
				|| pem.contains("PRIVATE KEY")
				|| tls::decode(pem.as_bytes())?.is_empty()
			{
				return Err("invalid public certificate".into());
			}
		}
		if tls::decode(self.certificate.as_bytes())?.len() != 1 {
			return Err("invalid server pin".into());
		}
		Ok(())
	}
	pub(super) fn insert(&self, c: &Server, doc: &mut DocumentMut) -> Result<()> {
		self.validate()?;
		let n = &self.name;
		if c.name == *n
			|| c.clients.contains_key(n)
			|| c.bind.as_deref() == Some(&self.address.to_string())
			|| c.replicas.values().any(|a| *a == self.address)
			|| c.members.contains_key(n)
			|| c.replicas.contains_key(n)
			|| c.replica_ca.contains_key(n)
		{
			return Err("conflicting server identity".into());
		}
		doc["replicas"][n] = value(self.address.to_string());
		doc["members"][n] = value(&self.certificate);
		doc["replica_ca"][n] = value(&self.ca);
		Ok(())
	}
}
