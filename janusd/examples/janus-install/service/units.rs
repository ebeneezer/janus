// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{Result, files::put, plan::Plan};
pub(super) fn write(p: &Plan) -> Result<()> {
	if p.alpine {
		let raw = include_str!("../../../../packaging/update/janusd.openrc");
		let script = if p.client.is_some() {
			raw.replace("# command_args", "command_args")
		} else {
			raw.into()
		};
		return put("/etc/init.d/janusd", script.as_bytes(), 0o755);
	}
	let mut unit = if let Some(config) = &p.client {
		let mut unit = include_str!("../../../../packaging/systemd/client.service").to_owned();
		let doc: toml::Table = toml::from_str(config)?;
		if let Some(dirs) = doc.get("restore_roots").and_then(|s| s.as_str()) {
			for dir in dirs.split(':') {
				let escaped = dir.replace('%', "%%").replace('\\', "\\\\").replace('"', "\\\"");
				unit.push_str(&format!("\n[Service]\nReadWritePaths=\"{escaped}\"\n"));
			}
		}
		unit
	} else {
		include_str!("../../../../packaging/systemd/janusd.service").into()
	};
	unit.push('\n');
	put("/etc/systemd/system/janusd.service", unit.as_bytes(), 0o644)?;
	put(
		"/etc/systemd/system/janusd-update.service",
		include_bytes!("../../../../packaging/update/janusd-update.service"),
		0o644,
	)
}
