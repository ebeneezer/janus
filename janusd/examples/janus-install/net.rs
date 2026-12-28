// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, ask};
use std::net::IpAddr;

mod addresses;
mod dns;
#[path = "../../src/janus_client/network/reach.rs"]
mod reach;
pub(super) use dns::url;

type Address = (String, IpAddr);

/// Select explicit web interfaces or exactly one address for Hive traffic.
pub(super) fn choose(client: bool, spec: Option<&str>) -> Result<Vec<Address>> {
	let mut list = addresses::read()?;
	if client {
		list.retain(|(name, ip)| {
			let area = match name.as_str() {
				"lo" => reach::Reach::Local,
				"tailscale0" => reach::Reach::Tail,
				_ => reach::Reach::Lan,
			};
			ip.is_loopback() || area.allows(*ip, *ip)
		});
	}
	if list.is_empty() {
		return Err("No eligible network addresses.".into());
	}
	let input;
	let choice = if let Some(value) = spec {
		value.trim()
	} else {
		for (i, (name, ip)) in list.iter().enumerate() {
			if client {
				println!("  {name}  {ip}");
			} else {
				println!("  {}. {name}  {ip}", i + 1);
			}
		}
		input = ask(if client {
			"Trusted HTTP interfaces (comma-separated names, lo for local only) [all]"
		} else {
			"Hive address (number or IP)"
		})?;
		input.trim()
	};
	if !client {
		let row = match choice.parse::<IpAddr>() {
			Ok(ip) => list.iter().find(|a| a.1 == ip),
			Err(_) => choice.parse::<usize>().ok().and_then(|i| list.get(i.checked_sub(1)?)),
		};
		return Ok(vec![row.ok_or("Choose one local address.")?.clone()]);
	}
	if !(choice == "all" || choice.is_empty() && spec.is_none()) {
		let names: Vec<_> = choice.split(',').map(str::trim).collect();
		if names.iter().any(|n| !list.iter().any(|a| a.0 == *n)) {
			return Err("Choose available interfaces only.".into());
		}
		list.retain(|a| names.contains(&a.0.as_str()));
	}
	Ok(list)
}
