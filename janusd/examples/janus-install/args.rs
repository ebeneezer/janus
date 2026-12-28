// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, ask, deploy, plan::Plan, system};
use std::env;
mod options;

pub(super) fn start() -> Result<()> {
	let mut args = env::args().skip(1).peekable();
	if matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
		println!(
			"Usage: janus-install [--client | --server] [--check | --yes] [--package FILE]
Client: --interfaces lo,eth0 | all   --backup-roots DIR[:DIR...]   --restore-roots DIR[:DIR...]
Server: --name NAME --address IP [--database HOST:PORT]
--check previews selection without installing. With --package, verify the signed file.
--yes confirms trusted networks on fresh hosts only. Supply the database password via stdin."
		);
		return Ok(());
	}
	let mut values = options::parse(args)?;
	let client = match (values.remove("--client"), values.remove("--server")) {
		(Some(_), Some(_)) => return Err("Select only one role.".into()),
		(Some(_), _) => true,
		(_, Some(_)) => false,
		_ => match ask("1. Client\n2. Server\nInstallation mode")?.as_str() {
			"1" => true,
			"2" => false,
			_ => return Err("Choose 1 or 2.".into()),
		},
	};
	let alpine = system::detect()?;
	let plan = Plan::read(client, alpine, values)?;
	deploy::apply(plan)
}
