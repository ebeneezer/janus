// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::janus_catalog::transport::contact::valid;
impl Settings {
	pub(in super::super) fn validate(&self) -> std::result::Result<(), &'static str> {
		if matches!(self.mode, Mode::Hive | Mode::Tailscale | Mode::Automatic) {
			return Ok(());
		}
		if !valid(&self.host) || self.host.ends_with('.') || self.host != self.host.to_ascii_lowercase() {
			return Err("Enter a fully qualified lower-case DNS name.");
		}
		if self.mode == Mode::Existing {
			return self
				.files()
				.read()
				.and_then(|v| v.load())
				.map(|_| ())
				.map_err(|_| "Check file access, certificate name, chain and key.");
		}
		if !self.terms {
			return Err("Review and accept the certificate authority terms.");
		}
		if self.mode == Mode::Custom {
			let uri = self
				.directory
				.parse::<hyper::Uri>()
				.map_err(|_| "Invalid ACME directory.")?;
			if uri.scheme_str() != Some("https")
				|| uri.authority().is_none_or(|a| a.as_str().contains('@'))
				|| self.directory.contains(['?', '#'])
			{
				return Err("Use an HTTPS directory URL without credentials or query.");
			}
		}
		if (!self.zone.is_empty() || !self.token.is_empty())
			&& (self.zone.len() != 32
				|| !self.zone.bytes().all(|b| b.is_ascii_hexdigit())
				|| self.token.is_empty()
				|| !self.token.bytes().all(|b| b.is_ascii_graphic()))
		{
			return Err("Enter a Cloudflare zone ID and restricted DNS token.");
		}
		Ok(())
	}
}
