// SPDX-License-Identifier: GPL-3.0-or-later
//! Install a system LaunchDaemon. The installed job always drops privileges.
use crate::BoxError;
use nix::unistd::{Uid, User};

mod files;
mod plist;
mod service;

type Result<T> = std::result::Result<T, BoxError>;
const BIN: &str = "/opt/janusd/janusd";
const JOB: &str = "/Library/LaunchDaemons/io.github.ebeneezer.janusd.plist";
const CONFIG: &str = "/etc/janusd.toml";
pub(super) const USAGE: &str = "  --bootstrap client USER [--local]\n  --bootstrap server USER NAME\n";

fn valid(s: &str) -> bool {
	!s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
}

pub(super) fn install(args: &[String]) -> Result<()> {
	let [role, account, extra @ ..] = args else {
		return Err(USAGE.into());
	};
	let client = role == "client";
	let config = match extra {
		[] if client => "web_interfaces = []\n".to_owned(),
		[flag] if client && flag == "--local" => "web_interfaces = [\"lo0\"]\n".to_owned(),
		[name] if role == "server" && valid(name) => format!("name = \"{name}\"\nbind = \"127.0.0.1:8421\"\n"),
		_ => return Err(USAGE.into()),
	};
	if !Uid::effective().is_root() || !valid(account) {
		return Err("Run with sudo and specify a service account.".into());
	}
	let user = User::from_name(account)?.ok_or("Unknown account.")?;
	if user.uid.is_root() || user.name != *account {
		return Err("A named non-root service account is required.".into());
	}
	let xml = plist::job(account, client);
	if service::present(&xml)? {
		return Ok(());
	}
	let port = if client { 8420 } else { 8421 };
	drop(std::net::TcpListener::bind(("127.0.0.1", port))?);
	let mut pending = files::stage(&user, &config, &xml)?;
	service::start(port)?;
	pending.commit();
	println!("Installed system LaunchDaemon for {role} on port {port}.");
	Ok(())
}
