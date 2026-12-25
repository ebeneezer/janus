// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Database, Result};
impl Database {
	pub fn validate(&self) -> Result<()> {
		self.check_adapter()?;
		if self.sqlite() {
			return Ok(());
		}
		let fields = [&self.host, &self.user, &self.catalog, &self.state];
		if self.backend.is_none() && fields.iter().all(|s| s.is_empty()) {
			return Ok(());
		}
		if self.backend.is_none()
			|| self.port == 0
			|| self.host.contains(',')
			|| self.host.len() > 1024
			|| fields[1..].iter().any(|s| s.len() > 63)
			|| fields.iter().any(|s| {
				s.trim().is_empty()
					|| s.trim() != s.as_str()
					|| s.chars().any(char::is_control)
					|| s.contains("://")
					|| s
						.to_ascii_lowercase()
						.split("password")
						.skip(1)
						.any(|v| v.trim_start().starts_with('='))
			})
			|| [&self.catalog, &self.state]
				.iter()
				.any(|s| matches!(s.as_str(), "template0" | "template1" | "postgres"))
		{
			return Err("invalid database parameters".into());
		}
		Ok(())
	}

	pub fn accepts(&self, new: &Self) -> bool {
		if new.sqlite() {
			return self.sqlite() && self.catalog == new.catalog
				|| self.trusted_endpoints.contains(&format!("sqlite:{}", new.catalog));
		}
		if self.backend == new.backend && self.host == new.host && self.port == new.port {
			return true;
		}
		let host = &new.host;
		let target = if host.contains(':') && !host.starts_with('/') {
			format!("[{host}]:{}", new.port)
		} else {
			format!("{host}:{}", new.port)
		};
		self.trusted_endpoints.contains(&target)
	}
}
