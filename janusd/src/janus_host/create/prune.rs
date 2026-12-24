// SPDX-License-Identifier: GPL-3.0-or-later
//! Dedicated CLI entry point. The scheduler uses the same validated jobs.
use super::{Result, Server, jobs, scope};
pub(crate) async fn run(check: bool) -> Result<()> {
	let c = Server::load().map_err(|_| "Cannot load settings.")?;
	if !check && c.backup.prune_days == 0 {
		return Ok(());
	}
	scope::verify(&c, true)?;
	if check {
		return Ok(());
	}
	if jobs::run(&c, false, true).await?["failed"] == true {
		return Err("Prune failed.");
	}
	Ok(())
}

pub(super) fn rules(two: bool, days: u32) -> Result<[String; 2]> {
	if days == 0 {
		return Err("Retention disabled.");
	}
	Ok(if two {
		[format!("--keep={days}d"), "--keep-secondly=1".into()]
	} else {
		[format!("--keep-within={days}d"), "--keep-last=1".into()]
	})
}
#[cfg(test)]
mod tests {
	use super::*;
	#[test]
	fn retention_is_not_the_interval() {
		for two in [true, false] {
			assert!(rules(two, 0).is_err())
		}
		assert_eq!(rules(true, 90).unwrap(), ["--keep=90d", "--keep-secondly=1"]);
		assert_eq!(rules(false, 90).unwrap(), ["--keep-within=90d", "--keep-last=1"]);
	}
}
