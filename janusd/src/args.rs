// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line argument parsing for the janusd binary.

use std::env;

/// Default bind address.
pub const DEFAULT_BIND: &str = "127.0.0.1:8420";

/// Sentinel returned by [`parse`] when `--help` was requested.
pub const HELP_REQUESTED: &str = "--help";

/// Parsed command-line arguments.
pub struct Args {
	/// Enable the browser client.
	pub client: bool,
	/// Address the service binds to.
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
	format!(
		"janusd {}\n\nUsage: janusd [OPTIONS]\n\nOptions:\n  --client          Serve the client web UI (default: server)\n  --bind ADDR       Listen address (default: {DEFAULT_BIND})\n  --create-hive NAME IP:PORT   Create first server\n  --issue-client NAME [PORT]   Invite client\n  --setup-client [PORT]        Read installer pipe\n  --web-certificate [PORT]     Web leaf (PEM)\n  --web-ca [PORT]              Hive root (PEM)\n  --web-bootstrap [--first] [PORT]       Browser setup (HTML)\n  --enroll-client [--first] [PORT]       Join from pipe\n  --recover-browser [PORT]     Pair browser\n  --trash           Process server Trash once\n  --check-prune     Check retention\n  --prune           Run retention\n  --server-card     Export server identity\n  --accept-server   Import trusted peer card from stdin\n  --update          Apply signed updates\n  --help            Show this help\n",
		env!("CARGO_PKG_VERSION")
	)
}
