// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CancellationToken, Router, Ui, api, bind, file, view};

pub(super) fn revision() -> Result<String, &'static str> {
	let mut bytes = [0; 16];
	aws_lc_rs::rand::fill(&mut bytes).map_err(|_| "Entropy unavailable.")?;
	Ok(format!("{:032x}", u128::from_le_bytes(bytes)))
}

impl Ui {
	pub(super) fn apply(
		&mut self,
		change: Option<api::Change>,
		app: &Router,
		stop: &mut CancellationToken,
		certs: &super::https::Live,
	) -> api::Answer {
		let available = view::names()?;
		let Some(data) = change else {
			return Ok(self.view(&available));
		};
		let stale = "Network settings changed. Reload interfaces.";
		let old = file::load().map_err(|_| stale)?;
		if self.fixed
			|| self.revision != data.revision
			|| old.bind != self.bind
			|| old.tailscale != self.tailscale
			|| old.web_interfaces != self.names
		{
			return Err(stale);
		}
		let names = data.names(&available)?;
		let revision = revision()?;
		let sockets =
			bind::devices(self.port, &names).map_err(|_| "Cannot open the selected interfaces on this port.")?;
		let mut next = old.clone();
		next.tailscale = false;
		next.bind = (self.port != 8420).then(|| format!("0.0.0.0:{}", self.port));
		next.web_interfaces = Some(names);
		file::store(&old, &next).map_err(|_| "Cannot save client settings. Reload interfaces.")?;
		self.names = next.web_interfaces;
		self.bind = next.bind;
		self.tailscale = false;
		self.revision = revision;
		self.sockets = sockets;
		self.start(app, stop, certs);
		Ok(self.view(&available))
	}
}
