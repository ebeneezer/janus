// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn interrupted_swap() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let home = tmp.path();
	let live = home.join("janusd");
	let prior = home.join(".before");
	fs::write(&live, b"before")?;
	fs::hard_link(&live, &prior)?;
	assert!(service::recover(home, |_| panic!("no switch"))?);
	fs::hard_link(&live, &prior)?;
	storage::replace(&live, b"after")?;
	let mut restarts = 0;
	assert!(service::recover(home, |p| {
		assert_eq!(fs::read(p)?, b"before");
		restarts += 1;
		Ok(())
	})?);
	assert_eq!(restarts, 1);
	assert!(!service::recover(home, |_| panic!("already restored"))?);
	Ok(())
}
#[test]
fn failed_activation() -> Result<()> {
	let tmp = tempfile::tempdir()?;
	let home = tmp.path();
	let live = home.join("janusd");
	let new = home.join("new");
	let failed = home.join("failed");
	fs::write(&live, b"before")?;
	fs::write(&new, b"after")?;
	let mut restarts = 0;
	let result = install::swap(home, &failed, 51, &new, |p| {
		restarts += 1;
		if fs::read(p)? == b"after" {
			return Err("test failure".into());
		}
		Ok(())
	});
	assert!(result.is_err());
	assert_eq!(restarts, 2);
	assert_eq!(fs::read(&live)?, b"before");
	assert_eq!(fs::read(&failed)?, b"51");
	assert!(!home.join(".before").exists());
	fs::write(&new, b"good")?;
	install::swap(home, &failed, 52, &new, |_| Ok(()))?;
	assert_eq!(fs::read(&live)?, b"good");
	assert!(!home.join(".before").exists());
	Ok(())
}
