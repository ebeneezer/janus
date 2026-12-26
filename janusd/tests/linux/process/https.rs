// SPDX-License-Identifier: GPL-3.0-or-later
//! Pin the public leaf exported by the disposable local service. Never bypass TLS checks.
use super::*;
impl Node {
	pub(in super::super) fn anonymous(&self) -> Command {
		let mut cmd = Command::new("curl");
		cmd.arg("-q");
		if let Some(tls) = &self.ca {
			cmd.arg("--cacert").arg(tls.path());
		}
		cmd
	}
	pub(in super::super) fn scheme(&self) -> &'static str {
		if self.ca.is_some() { "https" } else { "http" }
	}
	pub(in super::super) fn trust(&mut self, l: &Lab, config: &str) {
		let mut cert = tempfile::NamedTempFile::new().unwrap();
		until(10, || {
			let port = self.addr.rsplit(':').next().unwrap();
			let result = l.daemon("", config).args(["--web-certificate", port]).output().unwrap();
			if !result.status.success() {
				return false;
			}
			let pem = String::from_utf8(result.stdout).unwrap();
			assert!(pem.starts_with("-----BEGIN CERTIFICATE-----") && !pem.contains("PRIVATE"));
			cert.write_all(pem.as_bytes()).unwrap();
			true
		});
		self.ca = Some(cert);
	}
}
