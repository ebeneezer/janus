// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, files, package, plan::Plan, service, system, vault::Vault};
use std::{
	fs::{self, File},
	path::Path,
};
mod consent;

pub(super) fn apply(mut p: Plan) -> Result<()> {
	if p.check {
		if p.local.is_some() {
			let tmp = tempfile::tempdir()?;
			package::stage(tmp.path(), p.alpine, p.local.as_deref())?;
		}
		println!("Preview only. No service changes.");
		p.show();
		return Ok(());
	}
	if !nix::unistd::Uid::effective().is_root() {
		return Err("Run as root or use --check.".into());
	}
	let lock = File::open("/etc")?;
	lock.try_lock().map_err(|_| "Another installation is in progress.")?;
	let existing = consent::confirm(&p)?;
	if let Some(db) = &p.endpoint {
		p.password = Some(crate::server::password(db)?);
	}
	system::require(&p)?;
	if !Path::new("/opt").try_exists()? {
		use std::os::unix::fs::PermissionsExt;
		fs::create_dir("/opt")?;
		fs::set_permissions("/opt", fs::Permissions::from_mode(0o755))?;
	}
	let stage = tempfile::tempdir_in("/opt")?;
	package::stage(stage.path(), p.alpine, p.local.as_deref())?;
	let user = system::user(p.alpine)?;
	let mut previous = service::Previous::default();
	let result = (|| {
		if existing {
			previous.pause(p.alpine)?
		}
		let mut old = Vault::save(p.alpine)?;
		old.report();
		let status = files::write(&p, &user, &stage.path().join("janusd")).and_then(|_| service::start(&p));
		if status.is_err() {
			service::stop(p.alpine)?;
			Vault::save(p.alpine)?.report();
			old.restore()?;
		}
		status
	})();
	if result.is_err() {
		previous.resume(p.alpine)?
	}
	result?;
	p.show();
	Ok(())
}
