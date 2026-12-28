// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, borg};
use std::{
	fs::{self, OpenOptions},
	io::Write,
	os::unix::fs::{DirBuilderExt, OpenOptionsExt},
	path::Path,
};
use tokio::time::{Duration, timeout};

pub(super) async fn initialize(path: &Path, key: &Path, cfg: &crate::configuration::Server) -> Result<String> {
	if key.symlink_metadata().is_ok() {
		return Err("A retained key blocks this name. Check the removed repository on the server.");
	}
	fs::DirBuilder::new()
		.mode(0o700)
		.create(path)
		.map_err(|_| "Name unavailable or repository storage inaccessible.")?;
	let result = async {
		let (id, bytes) = timeout(Duration::from_secs(35), borg::init(path, cfg))
			.await
			.map_err(|_| "Borg initialization timed out.")??;
		let error = "Could not save the encrypted repository key.";
		let mut out = OpenOptions::new()
			.create_new(true)
			.mode(0o600)
			.write(true)
			.open(key)
			.map_err(|_| error)?;
		if out.write_all(&bytes).and_then(|_| out.sync_all()).is_err() {
			let _ = fs::remove_file(key);
			return Err(error);
		}
		Ok(id)
	}
	.await;
	// Never erase an initialized repository without a confirmed ID. Only remove an empty directory.
	if result.is_err() && fs::remove_dir(path).is_err() {
		tracing::warn!("unpublished directory needs attention");
	}
	result
}
