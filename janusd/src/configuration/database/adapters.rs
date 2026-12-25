// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Backend, Database, Result};
impl Database {
	pub fn portable(&self) -> bool {
		matches!(self.backend, Some(Backend::Mariadb | Backend::Mysql | Backend::Sqlite))
	}
	pub fn sqlite(&self) -> bool {
		self.backend == Some(Backend::Sqlite)
	}
	pub(super) fn check_adapter(&self) -> Result<()> {
		if self.sqlite() {
			let p = std::path::Path::new(&self.catalog);
			if !p.is_absolute()
				|| p.file_name().is_none()
				|| self.catalog.contains("//")
				|| self.catalog.contains("/./")
				|| self.catalog.contains("/../")
				|| self.catalog.chars().any(char::is_control)
				|| !self.host.is_empty()
				|| !self.state.is_empty()
				|| !self.user.is_empty()
				|| self.catalog.len() > 4096
				|| !self.catalog.ends_with(".sqlite3")
			{
				return Err("use one absolute local .sqlite3 path in catalog".into());
			}
		}
		if matches!(self.backend, Some(Backend::Mariadb | Backend::Mysql)) {
			for name in [&self.catalog, &self.state] {
				if !name
					.bytes()
					.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
					|| matches!(
						name.as_str(),
						"mysql" | "sys" | "information_schema" | "performance_schema"
					) {
					return Err("invalid database name".into());
				}
			}
			if self.catalog == self.state
				|| !self.host.starts_with('/') && self.host.contains(['/', '@', '?', '#', '%', '\\'])
			{
				return Err("invalid database endpoint or duplicate databases".into());
			}
		}
		Ok(())
	}
}
