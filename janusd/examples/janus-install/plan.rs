// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, ask, net, server};
use std::{
	collections::BTreeMap,
	net::{IpAddr, SocketAddr},
};
mod client;
mod read;
type Values = BTreeMap<String, String>;
pub(super) struct Plan {
	pub alpine: bool,
	pub check: bool,
	pub yes: bool,
	pub local: Option<String>,
	pub addresses: Vec<(String, IpAddr)>,
	pub client: Option<String>,
	pub name: String,
	pub endpoint: Option<String>,
	pub password: Option<String>,
}
impl Plan {
	/// Print one URL for each address accepted by the UI.
	pub fn show(&self) {
		if self.client.is_some() {
			if !self.check {
				println!("Open Janus on a trusted network and join with a Hive QR code.");
			}
			for (nic, ip) in &self.addresses {
				println!("{nic}  {}", net::url(*ip))
			}
		} else {
			println!(
				"First invitation at https://{}/",
				SocketAddr::new(self.addresses[0].1, 8421)
			);
			if !self.check {
				println!("Verify the fingerprint. Join promptly and configure the database in Server settings.");
			}
		}
	}
	pub fn settings(&self, gid: u32) -> Result<String> {
		if let Some(raw) = &self.client {
			return Ok(raw.clone());
		}
		server::prepare(
			&self.name,
			self.addresses[0].1,
			self.alpine,
			gid,
			self.endpoint.as_deref(),
			self.password.as_deref(),
		)
	}
}
