// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Members, Server};
pub(super) fn all(cfg: &Server) -> Members {
	cfg.clients
		.iter()
		.filter_map(|(name, ip)| {
			let pem = cfg.members.get(name).cloned().or_else(|| {
				let data = crate::janus_catalog::secret::read(&format!("{name}.pem")).ok()?;
				String::from_utf8(data).ok()
			})?;
			if !pem.starts_with("-----BEGIN CERTIFICATE-----") || pem.matches("-----BEGIN").count() != 1 {
				return None;
			}
			Some((*ip, pem))
		})
		.collect()
}
