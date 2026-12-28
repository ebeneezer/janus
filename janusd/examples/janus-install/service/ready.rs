// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Plan, Result, command, sleep};
use std::{
	fs,
	net::{SocketAddr, TcpStream},
};

pub(super) fn check(p: &Plan) -> Result<()> {
	let mut stable = 0;
	for _ in 0..40 {
		sleep(Duration::from_millis(250));
		let sockets = fs::read_to_string("/proc/net/unix")?;
		let ready = |name: &str| sockets.lines().any(|line| line.ends_with(name));
		let active = if p.client.is_some() {
			ready("@janusd-web-8420")
		} else {
			TcpStream::connect_timeout(&SocketAddr::new(p.addresses[0].1, 8421), Duration::from_millis(500)).is_ok()
		};
		if !ready("@janusd-update-v1") || !active {
			stable = 0;
			continue;
		}
		stable += 1;
		if stable == 5 {
			if p.alpine {
				return super::run("rc-service", &["janusd", "status"]);
			}
			for unit in ["janusd", "janusd-update"] {
				if !command("systemctl")
					.args(["is-active", "--quiet", unit])
					.status()?
					.success()
				{
					return Err("Inactive service.".into());
				}
			}
			return Ok(());
		}
	}
	Err("Janus or its signed updater did not start.".into())
}
