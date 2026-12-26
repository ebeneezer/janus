// SPDX-License-Identifier: GPL-3.0-or-later
//! Pin the certificate reference from enrollment. DNS is only a transport locator.
use super::{Remote, SocketAddr, TlsConnector};
use crate::janus_client::file::Identity;
use std::sync::{Arc, RwLock};
use tokio_rustls::rustls::pki_types::DnsName;

pub(crate) type Contact = Arc<RwLock<Option<String>>>;

pub(crate) fn valid(value: &str) -> bool {
	value.contains('.') && DnsName::try_from(value).is_ok()
}

impl Remote {
	pub(crate) fn new(address: SocketAddr, tls: TlsConnector, host: Option<String>) -> Self {
		Self {
			address,
			tls,
			host: Arc::new(RwLock::new(host.filter(|h| valid(h)))),
		}
	}
	pub(crate) fn load(name: &str, address: SocketAddr, tls: TlsConnector, id: &Identity) -> Self {
		Self::new(address, tls, id.get(&format!("dns:{name}")).cloned())
	}
	pub(crate) fn learn(&self, host: String) {
		if valid(&host) {
			*self.host.write().unwrap() = Some(host)
		}
	}
}
#[test]
fn reject_ambiguous_hosts() {
	for entry in ["localhost", "192.0.2.2", "a.local:80", "a/b.test", "a..b", "http://a.b"] {
		assert!(!valid(entry))
	}
	assert!(valid("hive.example.org"));
}
