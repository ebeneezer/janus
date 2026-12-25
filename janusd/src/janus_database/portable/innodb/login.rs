// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn options(d: &Database, name: &str) -> Result<AnyConnectOptions> {
	options_with(d, name, crate::janus_catalog::secret::get("database")?)
}
fn options_with(d: &Database, name: &str, password: Option<Vec<u8>>) -> Result<AnyConnectOptions> {
	let mut o: AnyConnectOptions = "mysql://localhost/".parse()?;
	let u = &mut o.database_url;
	let socket = d.host.starts_with('/');
	if socket {
		u.query_pairs_mut().append_pair("socket", &d.host).append_pair(
			"ssl-mode",
			if d.backend == Some(Backend::Mysql) {
				"required"
			} else {
				"disabled"
			},
		);
	} else {
		let host = if d.host.contains(':') {
			format!("[{}]", d.host)
		} else {
			d.host.clone()
		};
		u.set_host(Some(&host))?;
		u.set_port(Some(d.port)).map_err(|_| "invalid database port")?;
		u.query_pairs_mut().append_pair("ssl-mode", "verify_identity");
	}
	u.set_path(name);
	u.set_username(&d.user.replace('%', "%25"))
		.map_err(|_| "invalid login")?;
	match password {
		Some(p) if !p.is_empty() => {
			let pw = std::str::from_utf8(&p)?.replace('%', "%25");
			u.set_password(Some(&pw)).map_err(|_| "invalid password")?;
		}
		None if socket => (),
		_ => return Err("database password required".into()),
	}
	Ok(o)
}
#[cfg(test)]
mod tests;
