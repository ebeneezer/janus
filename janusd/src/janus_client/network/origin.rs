// SPDX-License-Identifier: GPL-3.0-or-later
use super::Ui;
impl Ui {
	/// Generate installer links from the listening address, never a request header.
	pub(super) fn origin(&self) -> std::io::Result<String> {
		let addr = self.sockets[0].0.local_addr()?;
		let host = self
			.bind
			.as_deref()
			.and_then(|s| s.rsplit_once(':'))
			.map(|(name, _)| name.to_ascii_lowercase())
			.filter(|name| crate::janus_catalog::transport::contact::valid(name) && !name.ends_with('.'))
			.unwrap_or_else(|| match addr.ip().to_canonical() {
				ip if ip.is_unspecified() => "localhost".into(),
				std::net::IpAddr::V6(ip) => format!("[{ip}]"),
				ip => ip.to_string(),
			});
		Ok(if self.port == 80 {
			format!("http://{host}")
		} else {
			format!("http://{host}:{}", self.port)
		})
	}
}
