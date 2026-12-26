// SPDX-License-Identifier: GPL-3.0-or-later
//! Import only the local CLI's active CA, or the private leaf before enrollment.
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
	pub(in super::super) fn web(&self, action: &str) -> Command {
		let mut cli = Command::new(binary());
		cli.env_clear()
			.env("TOKIO_WORKER_THREADS", "2")
			.args([action, self.addr.rsplit(':').next().unwrap()]);
		cli
	}
	fn export(&self, action: &str) -> Option<String> {
		let out = self.web(action).output().unwrap();
		if !out.status.success() {
			assert!(!String::from_utf8_lossy(&out.stdout).contains("-----BEGIN"));
			return None;
		}
		let pem = String::from_utf8(out.stdout).unwrap();
		assert!(pem.starts_with("-----BEGIN CERTIFICATE-----") && !pem.contains("PRIVATE"));
		Some(pem)
	}
	fn pin(&self, pem: &str) {
		fs::write(self.ca.as_ref().unwrap().path(), pem).unwrap();
	}
	pub(super) fn trust(&mut self) {
		self.ca = Some(tempfile::NamedTempFile::new().unwrap());
		until(15, || {
			let Some(leaf) = self.export("--web-certificate") else {
				return false;
			};
			self.pin(&self.export("--web-ca").unwrap_or(leaf));
			true
		});
	}
	/// Wait for issuance after joining, before opening the next TLS connection.
	pub(in super::super) fn hive_ca(&self) -> String {
		let mut ca = None;
		until(20, || {
			ca = self.export("--web-ca");
			ca.is_some()
		});
		let pem = ca.unwrap();
		self.pin(&pem);
		pem
	}
}
