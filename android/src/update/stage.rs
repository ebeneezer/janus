// SPDX-License-Identifier: GPL-3.0-or-later
//! Stage at most one signed APK for this activity, without starting an installer.
use super::{Result, Staged, feed, ota};

pub(super) async fn check(current: u32, manual: bool, cache: &mut Staged) -> Result<u32> {
	let tag = tokio::time::timeout(
		std::time::Duration::from_secs(if manual { 20 } else { 5 }),
		feed::latest(),
	)
	.await??;
	if let Some((ref previous, code, _)) = *cache
		&& previous == &tag
		&& code > current
	{
		return Ok(code);
	}
	if !manual && tag == env!("CARGO_PKG_VERSION") {
		*cache = None;
		return Ok(0);
	}
	let Some(data) = feed::download(&tag).await? else {
		*cache = None;
		return Ok(0);
	};
	let key = include_bytes!(env!("JANUS_ANDROID_PUBLIC_KEY"));
	let (code, apk) = ota::verify(&data, key, 0).ok_or("invalid Janus update")?;
	if code <= current {
		*cache = None;
		return Ok(0);
	}
	*cache = Some((tag, code, data.slice(data.len() - apk.len()..)));
	Ok(code)
}
