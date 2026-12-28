// SPDX-License-Identifier: GPL-3.0-or-later
//! Select a reader only from the probed local executable.
use super::{Inventory, Path, Result, Value};
use std::{collections::HashMap, path::PathBuf};

mod blocks;
mod cache;
pub(super) use cache::{Cache, Mark};
mod bytes;
mod checkpoint;
mod command;
mod header;
mod inventory;
mod modern;
mod revision;
mod view;
pub(super) use bytes::{bytes, hex, raw};
pub(super) use header::Archive;
use revision::Revision;
pub(super) use revision::prepare;

pub struct Source {
	pub dir: tempfile::TempDir,
	repo: PathBuf,
	details: HashMap<String, Value>,
	tx: Revision,
}
impl Source {
	/// Capture and validate a single repository inventory.
	pub async fn open(path: &Path) -> Result<(Self, Inventory)> {
		let tx = match crate::configuration::borg::series().as_deref() {
			Some("1") => Revision::Legacy(view::revision(path)?),
			Some("2") => Revision::modern(path)?,
			_ => return Err("incompatible Borg".into()),
		};
		let mut src = Self {
			dir: tempfile::tempdir()?,
			repo: path.to_owned(),
			details: HashMap::new(),
			tx,
		};
		let inv = match src.tx {
			Revision::Legacy(n) => src.inventory(n).await?,
			Revision::Modern(_) => src.modern_inventory().await?,
		};
		src.check()?;
		Ok((src, inv))
	}

	/// Read metadata by the exact ID selected in this inventory.
	pub(super) async fn header(&mut self, hash: &str) -> Result<Archive> {
		match self.tx {
			Revision::Legacy(_) => self.legacy_header(hash).await,
			Revision::Modern(_) => self.modern_header(hash).await,
		}
	}
}
