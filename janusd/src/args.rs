// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line argument parsing for the janusd binary.

use std::env;

/// Default HTTP bind address.
const DEFAULT_BIND: &str = "127.0.0.1:8420";

/// Sentinel returned by [`parse`] when `--help` was requested.
pub const HELP_REQUESTED: &str = "--help";

/// Parsed command-line arguments.
pub struct Args {
	/// Enable the browser client.
	pub client: bool,
	/// Address the HTTP server binds to.
	pub bind: String,
	/// Path of the config SQLite database.
	pub config_db: String,
}

/// Parses `env::args`; `--help` yields [`HELP_REQUESTED`].
pub fn parse() -> Result<Args, String> {
	let mut client = false;
	let mut bind = DEFAULT_BIND.to_string();
	let mut config_db = None;
	let mut args = env::args().skip(1);
	while let Some(arg) = args.next() {
		match arg.as_str() {
			"--client" => client = true,
			"--help" => return Err(HELP_REQUESTED.to_string()),
			"--bind" => bind = args.next().ok_or("--bind requires a value")?,
			"--config-db" => config_db = Some(args.next().ok_or("--config-db requires a value")?),
			other => return Err(format!("unknown argument: {other}")),
		}
	}
	let config_db = match config_db {
		Some(path) => path,
		None => crate::config_path::default_config_db()?,
	};
	Ok(Args {
		client,
		bind,
		config_db,
	})
}

/// Returns the usage text.
pub fn help() -> String {
	format!(
		"janusd {}\n\nUsage: janusd [OPTIONS]\n\nOptions:\n  --client          Serve the client web UI (default: server)\n  --bind ADDR       Bind address (default: {DEFAULT_BIND})\n  --config-db PATH  Config database path\n  --help            Show this help\n",
		env!("CARGO_PKG_VERSION")
	)
}
