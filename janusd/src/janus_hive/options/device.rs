// SPDX-License-Identifier: GPL-3.0-or-later
//! Save the device view separately from Hive availability.
use super::{Code, Layout};
use crate::janus_client::file;

pub(super) fn local() -> Result<Option<Layout>, Code> {
	let cfg = file::load().map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
	Ok(cfg.workspace.filter(Layout::valid))
}

pub(super) fn save(layout: &Layout, importing: bool) -> Result<(), Code> {
	if !layout.valid() {
		return Err(Code::BAD_REQUEST);
	}
	for _ in 0..3 {
		let old = file::load().map_err(|_| Code::INTERNAL_SERVER_ERROR)?;
		if old.workspace.as_ref() == Some(layout) || importing && old.workspace.as_ref().is_some_and(Layout::valid) {
			return Ok(());
		}
		let mut new = old.clone();
		new.workspace = Some(layout.clone());
		if file::store(&old, &new).is_ok() {
			return Ok(());
		}
	}
	Err(Code::INTERNAL_SERVER_ERROR)
}

#[cfg(test)]
mod tests;
