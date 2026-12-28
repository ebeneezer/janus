// SPDX-License-Identifier: GPL-3.0-or-later
//! One static x86-64 Linux bootstrap. Only janusd remains installed.
use std::{
	io::{self, IsTerminal, Write},
	process::{Command, ExitCode},
};
mod args;
mod deploy;
#[path = "../../../packaging/update/envelope.rs"]
mod envelope;
mod files;
mod net;
mod package;
mod plan;
#[path = "../../../packaging/update/platform.rs"]
pub mod platform;
mod server;
mod service;
mod system;
#[path = "../../../packaging/update/target.rs"]
mod target;
mod vault;
#[path = "../../../packaging/update/version.rs"]
mod version;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const VERSION: &str = env!("CARGO_PKG_VERSION");
fn ask(prompt: &str) -> Result<String> {
	if !io::stdin().is_terminal() {
		return Err("Interactive terminal required. See --help.".into());
	}
	print!("{prompt} > ");
	io::stdout().flush()?;
	let mut s = String::new();
	if io::stdin().read_line(&mut s)? == 0 {
		return Err("End of input".into());
	}
	Ok(s.trim().into())
}
fn command(name: &str) -> Command {
	let mut c = Command::new(name);
	c.env_clear()
		.env("PATH", "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin")
		.env("HOME", "/root")
		.env("LC_ALL", "C");
	c
}
fn run(name: &str, args: &[&str]) -> Result<()> {
	if !command(name).args(args).status()?.success() {
		return Err(format!("{name} failed").into());
	}
	Ok(())
}
fn main() -> ExitCode {
	nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_truncate(0o077));
	println!("Janus {VERSION} · Linux x86-64");
	match args::start() {
		Ok(()) => ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("Janus installer: {e}");
			ExitCode::FAILURE
		}
	}
}
