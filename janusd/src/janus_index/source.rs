// SPDX-License-Identifier: GPL-3.0-or-later
//! Read the manifest and archive headers with the configured Borg 1.4 CLI.
use super::{Inventory, Path, Result, Value};
use std::{collections::HashMap, path::PathBuf};

mod bytes;
mod checkpoint;
mod command;
mod header;
mod inventory;
mod view;
pub(super) use bytes::{bytes, hex, raw};
pub(super) use header::Archive;

pub struct Source {
	pub dir: tempfile::TempDir,
	repo: PathBuf,
	names: HashMap<String, String>,
	tx: u64,
}
impl Source {
	pub async fn open(path: &Path) -> Result<(Self, Inventory)> {
		if crate::configuration::borg::series().as_deref() != Some("1") {
			return Err("incompatible Borg".into());
		}
		let mut src = Self {
			dir: tempfile::tempdir()?,
			repo: path.to_owned(),
			names: HashMap::new(),
			tx: view::revision(path)?,
		};
		let inv = src.inventory().await?;
		src.check()?;
		Ok((src, inv))
	}
	pub(super) fn check(&self) -> Result<()> {
		if view::revision(&self.repo)? != self.tx {
			return Err("repository busy".into());
		}
		Ok(())
	}
	pub async fn dump(&self, name: &str) -> Result<tempfile::TempDir> {
		let work = tempfile::tempdir_in(&self.dir)?;
		let target = view::location(&self.repo, work.path(), name)?;
		let ok = command::borg(work.path())?
			.args(["debug", "dump-archive-items"])
			.arg(target)
			.status()
			.await?;
		self.check()?;
		if !ok.success() {
			return Err("Borg failed".into());
		}
		Ok(work)
	}
}
