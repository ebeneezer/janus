// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;

/// Resolves the default config DB path from `XDG_DATA_HOME` or `HOME`.
pub(crate) fn default_config_db() -> Result<String, String> {
	if let Ok(dir) = env::var("XDG_DATA_HOME")
		&& !dir.is_empty()
	{
		return Ok(format!("{dir}/janusd/config.sqlite3"));
	}
	if let Ok(home) = env::var("HOME")
		&& !home.is_empty()
	{
		return Ok(format!("{home}/.local/share/janusd/config.sqlite3"));
	}
	Err("neither XDG_DATA_HOME nor HOME is set; pass --config-db".to_string())
}
