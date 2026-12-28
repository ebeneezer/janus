// SPDX-License-Identifier: GPL-3.0-or-later
//! Local installer. No listening TCP port, filesystem socket or polling.
use super::{Public, Result, SOCKET, receive, service, version};
use std::{
	fs::File,
	os::{
		linux::net::SocketAddrExt,
		unix::{
			net::{SocketAddr, UnixListener},
			process::CommandExt,
		},
	},
	path::Path,
	process::Command,
};
/// Run the protected activation half of Janus, independent of the web service.
pub(crate) async fn listen() -> Result<()> {
	if !nix::unistd::geteuid().is_root() {
		return Err("installer requires root".into());
	}
	let uid = nix::unistd::User::from_name("janusd")?
		.ok_or("missing service account")?
		.uid
		.as_raw();
	let home = Path::new("/opt/janusd");
	let live = home.join("janusd");
	let state = Path::new("/var/lib/janus-update");
	let lock = File::open(state)?;
	lock.try_lock()?;
	service::recover(home, service::restart)?;
	let key = Public::load(Path::new("/etc/janusd/release.der"))?;
	let socket = UnixListener::bind_addr(&SocketAddr::from_abstract_name(&SOCKET[1..])?)?;
	socket.set_nonblocking(true)?;
	let listener = tokio::net::UnixListener::from_std(socket)?;
	let active = version::number(env!("CARGO_PKG_VERSION"))?;
	tracing::info!("signed update installer ready");
	loop {
		if !service::same(Path::new("/proc/self/exe"), &live)? {
			return Err(Command::new(&live).arg("--install-updates").exec().into());
		}
		let (mut client, _) = listener.accept().await?;
		if !client.peer_cred().is_ok_and(|p| p.uid() == uid) {
			continue;
		}
		let failed = state.join("failed");
		if let Err(e) = receive::activate(&mut client, &key, home, &failed, active).await {
			tracing::warn!(%e,"update not activated");
		}
	}
}
