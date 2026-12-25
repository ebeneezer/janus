// SPDX-License-Identifier: GPL-3.0-or-later
use super::{JOB, Result};
use std::{fs, io, process::Command, time::Duration};

const TARGET: &str = "system/io.github.ebeneezer.janusd";
fn ctl(args: &[&str]) -> io::Result<bool> {
	Ok(Command::new("/bin/launchctl").args(args).output()?.status.success())
}

pub(super) fn present(xml: &str) -> Result<bool> {
	if ctl(&["print", TARGET])? {
		if fs::symlink_metadata(JOB)?.is_file() && fs::read_to_string(JOB)? == xml {
			println!("Already registered. Configuration and executable unchanged.");
			return Ok(true);
		}
		return Err("Conflicting LaunchDaemon. Existing service unchanged.".into());
	}
	Ok(false)
}

pub(super) fn start(port: u16) -> Result<()> {
	if !Command::new("/usr/bin/plutil").args(["-lint", JOB]).status()?.success() {
		return Err("Invalid LaunchDaemon property list.".into());
	}
	let status = Command::new("/bin/launchctl")
		.args(["bootstrap", "system", JOB])
		.status()?;
	if !status.success() {
		return Err("Cannot register LaunchDaemon.".into());
	}
	for _ in 0..150 {
		std::thread::sleep(Duration::from_millis(100));
		if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() && ctl(&["print", TARGET]).unwrap_or(false) {
			return Ok(());
		}
	}
	let _ = ctl(&["bootout", TARGET]);
	Err("Service did not open the requested port.".into())
}
