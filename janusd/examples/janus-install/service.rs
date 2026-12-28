// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, command, plan::Plan, run};
use std::{path::Path, thread::sleep, time::Duration};
mod cron;
mod previous;
mod units;
pub(super) use previous::Previous;
fn ctl(args: &[&str]) -> Result<()> {
	run("systemctl", args)
}

pub(super) fn start(p: &Plan) -> Result<()> {
	if p.client.is_none() {
		std::net::TcpListener::bind((p.addresses[0].1, 8421))
			.map_err(|err| format!("Hive port 8421 unavailable ({err})"))?;
	}
	units::write(p)?;
	if p.alpine {
		run("rc-update", &["add", "janusd", "default"])?;
		run("rc-service", &["janusd", "start"])?;
	} else {
		ctl(&["daemon-reload"])?;
		ctl(&["enable", "--now", "janusd-update.service", "janusd.service"])?;
	}
	ready::check(p)
}
mod ready;
pub(super) fn stop(alpine: bool) -> Result<()> {
	if alpine {
		if Path::new("/etc/init.d/janusd").is_file() {
			run("rc-service", &["--ifstarted", "janusd", "stop"])?;
			if Path::new("/etc/runlevels/default/janusd").exists() {
				run("rc-update", &["del", "janusd", "default"])?;
			}
		}
	} else {
		for unit in ["janusd-update.timer", "janusd-update.service", "janusd.service"] {
			if Path::new("/etc/systemd/system").join(unit).exists() {
				ctl(&["stop", unit])?;
				ctl(&["disable", unit])?;
			}
		}
	}
	Ok(())
}
