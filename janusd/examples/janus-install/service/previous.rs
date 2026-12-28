// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Path, Result, command, cron, ctl, run, stop};
#[derive(Default)]
pub(crate) struct Previous {
	active: Vec<&'static str>,
	enabled: Vec<&'static str>,
	cron: Option<String>,
}
impl Previous {
	pub(crate) fn pause(&mut self, alpine: bool) -> Result<()> {
		if alpine {
			if Path::new("/etc/runlevels/default/janusd").exists() {
				self.enabled.push("janusd")
			}
			if Path::new("/run/openrc/started/janusd").exists() {
				self.active.push("janusd")
			}
			self.cron = cron::remove()?;
		} else {
			for name in ["janusd.service", "janusd-update.service", "janusd-update.timer"] {
				if !Path::new("/etc/systemd/system").join(name).exists() {
					continue;
				}
				let query = |op| command("systemctl").args([op, name]).output();
				if query("is-enabled")?.status.success() {
					self.enabled.push(name)
				}
				if query("is-active")?.status.success()
					&& (name != "janusd-update.service" || !Path::new("/etc/systemd/system/janusd-update.timer").exists())
				{
					self.active.push(name)
				}
			}
		}
		stop(alpine)
	}
	pub(crate) fn resume(&self, alpine: bool) -> Result<()> {
		if alpine {
			if let Some(old) = &self.cron {
				cron::write(old)?
			}
			if !self.enabled.is_empty() {
				run("rc-update", &["add", "janusd", "default"])?
			}
			if !self.active.is_empty() {
				run("rc-service", &["janusd", "start"])?
			}
		} else {
			ctl(&["daemon-reload"])?;
			for name in &self.enabled {
				ctl(&["enable", name])?
			}
			for name in &self.active {
				ctl(&["start", name])?
			}
		}
		Ok(())
	}
}
