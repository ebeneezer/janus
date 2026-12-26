// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) struct Running {
	pub hub: crate::janus_hive::Hub,
	pub tx: watch::Sender<Option<Endpoint>>,
	pub report: watch::Sender<Report>,
	pub current: Option<Certificate>,
}
impl Running {
	pub fn activate(&mut self, c: Certificate, provider: &str, renew: i64) -> Check<()> {
		if self.current.as_ref() != Some(&c) {
			let tls = c.load().map_err(|_| INVALID)?;
			self.current = Some(c);
			self.tx.send_replace(Some(tls));
		}
		let status = if provider == "Private" {
			"Temporary local certificate. Enroll this client or configure a provider."
		} else {
			"Active"
		};
		self.report.send_replace(Report {
			provider: provider.into(),
			renew,
			status,
		});
		Ok(())
	}
	pub fn store(&mut self, old: &file::Client, mut next: file::Client, cert: Certificate) -> Check<()> {
		cert.load().map_err(|_| INVALID)?;
		next.https = Some(cert.clone());
		next.acme = None;
		if old != &next {
			file::store(old, &next).map_err(|_| SAVE)?
		}
		let meta = next.tls_state.unwrap_or_default();
		self.activate(cert, &meta.provider, meta.renew)
	}
	pub fn restore(&mut self, cfg: &file::Client) {
		if self.current.is_none()
			&& let Some(a) = &cfg.acme
			&& let Ok(c) = a.read()
		{
			let _ = self.activate(c, "Existing certificate", 0);
		}
		if self.current.is_none()
			&& let Some(c) = &cfg.https
		{
			let m = cfg.tls_state.clone().unwrap_or_default();
			if c.local && !m.root.is_empty() && !c.pinned(&m.root) {
				return;
			}
			let source = if c.pinned(&m.root) {
				"Janus Hive"
			} else if c.local && m.root.is_empty() {
				"Private"
			} else if m.provider.is_empty() {
				"Existing certificate"
			} else {
				&m.provider
			};
			let _ = self.activate(c.clone(), source, m.renew);
		}
	}
}
