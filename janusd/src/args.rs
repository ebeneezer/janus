// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line argument parsing for the janusd binary.

use std::env;

/// Default HTTP bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8420";

/// Sentinel returned by [`parse`] when `--help` was requested.
pub const HELP_REQUESTED: &str = "--help";

/// Parsed command-line arguments.
pub struct Args {
	/// Enable the browser client.
	pub client: bool,
	/// Address the HTTP server binds to.
	pub bind: Option<String>,
}

/// Parses `env::args`; `--help` yields [`HELP_REQUESTED`].
pub fn parse() -> Result<Args, String> {
	let mut client = false;
	let mut bind = None;
	let mut args = env::args().skip(1);
	while let Some(arg) = args.next() {
		match arg.as_str() {
			"--client" => client = true,
			"--help" => return Err(HELP_REQUESTED.to_string()),
			"--bind" => bind = Some(args.next().ok_or("--bind requires a value")?),
			other => return Err(format!("unknown argument: {other}")),
		}
	}
	Ok(Args { client, bind })
}

/// Returns the usage text.
pub fn help() -> String {
	#[cfg(target_os = "macos")]
	let setup = crate::janus_launchd::USAGE;
	#[cfg(not(target_os = "macos"))]
	let setup = "";
	format!(
		"janusd {}\n\nUsage: janusd [OPTIONS]\n\nOptions:\n  --client          Serve the client web UI (default: server)\n  --bind ADDR       Listen address (server: {DEFAULT_BIND}, client: all interfaces on 8420)\n  --trash           Process server Trash once\n  --check-prune     Verify all retention targets without pruning\n  --prune           Run configured archive retention once\n  --server-card     Export public server identity for trusted exchange\n  --accept-server   Import trusted peer card from stdin\n  --update          Apply signed updates (Linux x86-64 GNU or musl)\n{setup}  --help            Show this help\n",
		env!("CARGO_PKG_VERSION")
	)
}
