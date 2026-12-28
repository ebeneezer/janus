// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::io::{self, IsTerminal};
impl Plan {
	pub(crate) fn read(is_client: bool, alpine: bool, mut v: Values) -> Result<Self> {
		let check = v.remove("--check").is_some();
		let yes = v.remove("--yes").is_some();
		if yes && check {
			return Err("Choose --check or --yes.".into());
		}
		let auto = yes || !io::stdin().is_terminal();
		let local = v.remove("--package");
		let option = if is_client { "--interfaces" } else { "--address" };
		let spec = v.remove(option);
		if auto && spec.is_none() {
			return Err(format!("Missing {option}.").into());
		}
		let addresses = net::choose(is_client, spec.as_deref())?;
		let mut name = String::new();
		let mut endpoint = None;
		let mut client = None;
		if is_client {
			client = Some(client::settings(&addresses, &mut v, auto)?)
		} else {
			name = match v.remove("--name") {
				Some(n) => n,
				None if auto => return Err("Missing --name.".into()),
				None => ask("Hive server name")?,
			};
			server::validate(&name)?;
			endpoint = match v.remove("--database") {
				None if !auto => {
					Some(ask("Trusted database host:port or /socket:port [SQLite only]")?).filter(|s| !s.is_empty())
				}
				x => x,
			};
			server::check_endpoint(endpoint.as_deref())?;
		}
		if !v.is_empty() {
			return Err("Option does not apply to role.".into());
		}
		Ok(Self {
			alpine,
			check,
			yes,
			local,
			addresses,
			client,
			name,
			endpoint,
			password: None,
		})
	}
}
