// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, run};
use nix::unistd::{Group, User};

pub(in super::super) fn user(alpine: bool) -> Result<User> {
	let group = Group::from_name("janusd")?;
	if User::from_name("janusd")?.is_none() {
		if group.is_none() {
			run("addgroup", &[if alpine { "-S" } else { "--system" }, "janusd"])?;
		}
		if alpine {
			run(
				"adduser",
				&[
					"-S",
					"-D",
					"-H",
					"-h",
					"/var/lib/janusd",
					"-s",
					"/sbin/nologin",
					"-G",
					"janusd",
					"janusd",
				],
			)?;
		} else {
			run(
				"adduser",
				&[
					"--system",
					"--no-create-home",
					"--home",
					"/var/lib/janusd",
					"--ingroup",
					"janusd",
					"--shell",
					"/usr/sbin/nologin",
					"janusd",
				],
			)?;
		}
	}
	let u = User::from_name("janusd")?.ok_or("Cannot resolve janusd.")?;
	let g = Group::from_name("janusd")?.ok_or("Missing janusd group.")?;
	if u.uid.is_root()
		|| u.gid.as_raw() == 0
		|| u.gid != g.gid
		|| g.mem.iter().any(|m| m != "janusd")
		|| !matches!(u.shell.file_name().and_then(|s| s.to_str()), Some("nologin" | "false"))
	{
		return Err("Require a dedicated unprivileged janusd user and group without login.".into());
	}
	Ok(u)
}
