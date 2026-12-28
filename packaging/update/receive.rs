// SPDX-License-Identifier: GPL-3.0-or-later
//! Check signature, target, version and rollback state before touching the executable.
use super::{Public, Result, install, version::LIMIT};
use std::{fs, path::Path, time::Duration};
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::UnixStream,
	time::timeout,
};
pub(super) async fn activate(s: &mut UnixStream, key: &Public, home: &Path, failed: &Path, active: u64) -> Result<()> {
	let skip = if failed.try_exists()? {
		fs::read_to_string(failed)?.trim().parse()?
	} else {
		0
	};
	let read = async {
		let n = s.read_u64().await?;
		if n <= active || n == skip {
			s.write_u8(0).await?;
			return Ok(None);
		}
		s.write_u8(1).await?;
		let len = s.read_u32().await? as usize;
		if !(65..=LIMIT).contains(&len) {
			return Err("invalid package length".into());
		}
		let mut bytes = vec![0; len];
		s.read_exact(&mut bytes).await?;
		if key.verify(&bytes) != Some(n) {
			return Err("invalid signed package".into());
		}
		s.write_u8(2).await?;
		if s.read_u8().await? != 3 {
			return Err("activation not confirmed".into());
		}
		Ok::<_, crate::BoxError>(Some((n, bytes)))
	};
	let Some((n, bytes)) = timeout(Duration::from_secs(60), read).await?? else {
		return Ok(());
	};
	tracing::info!(release = n, "verified GitHub package");
	install::activate(home, failed, n, &bytes).await?;
	if failed.try_exists()? {
		fs::remove_file(failed)?;
	}
	Ok(())
}
