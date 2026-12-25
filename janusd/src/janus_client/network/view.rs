// SPDX-License-Identifier: GPL-3.0-or-later
use super::{SocketAddr, Ui};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[cfg(target_os = "macos")]
pub(super) use super::darwin::names;

#[cfg(not(target_os = "macos"))]
/// The client service permits Internet sockets but does not need a netlink socket.
pub(super) fn names() -> Result<BTreeSet<String>, &'static str> {
	let data = std::fs::read_to_string("/proc/net/dev").map_err(|_| "Cannot read network interfaces.")?;
	let names: BTreeSet<_> = data
		.lines()
		.skip(2)
		.filter_map(|s| s.rsplit_once(':'))
		.map(|(s, _)| s.trim().to_owned())
		.filter(|s| !s.is_empty())
		.collect();
	if names.is_empty() {
		return Err("No network interfaces available.");
	}
	Ok(names)
}

impl Ui {
	pub(super) fn view(&self, available: &BTreeSet<String>) -> Value {
		let mut selected = self.names.clone().unwrap_or_default();
		if self.fixed || self.tailscale || self.names.is_none() {
			selected.clear();
			if self.tailscale {
				selected.push("tailscale0".to_owned());
			} else if let Some(a) = self.bind.as_deref().and_then(|b| b.parse::<SocketAddr>().ok()) {
				if a.ip().is_loopback() {
					selected.push(if cfg!(target_os = "macos") { "lo0" } else { "lo" }.to_owned());
				} else if !a.ip().is_unspecified() {
					selected.push(a.ip().to_string());
				}
			} else if let Some(host) = &self.bind {
				selected.push(host.clone());
			}
		}
		let rows: Vec<_> = available
			.iter()
			.map(|name| json!({"name":name,"addresses":[]}))
			.collect();
		json!({"interfaces":rows,"selected":(!selected.is_empty()).then_some(selected),"port":self.port,
			"revision":self.revision,"tailscale":self.tailscale,"fixed":self.fixed})
	}
}
