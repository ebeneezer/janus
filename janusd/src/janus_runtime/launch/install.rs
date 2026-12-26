// SPDX-License-Identifier: GPL-3.0-or-later
//! Create both artifacts exclusively. An interrupted installation never resumes implicitly.
use super::{Result, Server};
use std::{
	env, fs,
	io::Write,
	net::SocketAddr,
	path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, value};
mod private;

pub(super) fn provision() -> Result<super::Initial> {
	let args: Vec<_> = env::args().skip(2).collect();
	let [name, bind] = args.as_slice() else {
		return Err("usage: janusd --create-hive NAME IP:PORT".into());
	};
	let addr: SocketAddr = bind.parse()?;
	if addr.port() == 0 || addr.ip().is_unspecified() || addr.ip().is_multicast() {
		return Err("specific server address required".into());
	}
	let mut doc = DocumentMut::new();
	doc["name"] = value(name);
	doc["bind"] = value(addr.to_string());
	doc["hive_founded"] = value(false);
	let raw = doc.to_string();
	Server::parse(&raw)?;

	let path = PathBuf::from(env::var_os("JANUSD_CONFIG").unwrap_or_else(|| "/etc/janusd.toml".into()));
	let identity = crate::janus_catalog::credential("identity")?;
	let lock = private::check(&path, &identity)?;
	let socket = std::net::TcpListener::bind(addr)?;
	socket.set_nonblocking(true)?;
	let pair = rcgen::generate_simple_self_signed(vec![addr.ip().to_string()])?;
	let cert = pair.cert.pem();
	let bundle = serde_json::json!({"ca.pem":cert,"cert.pem":cert,"key.pem":pair.signing_key.serialize_pem()});
	create(&identity, &serde_json::to_vec(&bundle)?)?;
	create(&path, raw.as_bytes())?;
	drop(lock);
	Ok((raw, socket))
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
	let dir = path.parent().ok_or("missing installation directory")?;
	let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
	tmp.write_all(bytes)?;
	tmp.as_file().sync_all()?;
	tmp.persist_noclobber(path)?;
	fs::File::open(dir)?.sync_all()?;
	Ok(())
}
