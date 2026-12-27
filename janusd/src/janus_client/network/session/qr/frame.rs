// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Size {
	width: usize,
	height: usize,
}

pub(super) async fn decode(size: Size, req: Request) -> Result<String, Code> {
	static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
	let Size { width, height } = size;
	if !matches!(req.headers().get(header::CONTENT_TYPE),Some(t) if t=="application/octet-stream") {
		return Err(Code::UNSUPPORTED_MEDIA_TYPE);
	}
	if width.min(height) < 40 || width.max(height) > 2400 {
		return Err(Code::BAD_REQUEST);
	}
	let guard = BUSY.try_lock().map_err(|_| Code::TOO_MANY_REQUESTS)?;
	let n = width * height;
	let data = timeout(Duration::from_secs(10), to_bytes(req.into_body(), n))
		.await
		.map_err(|_| Code::REQUEST_TIMEOUT)?
		.map_err(|_| Code::PAYLOAD_TOO_LARGE)?;
	if data.len() != n {
		return Err(Code::BAD_REQUEST);
	}
	tokio::task::spawn_blocking(move || {
		let found = reader::decode(width, height, data.to_vec());
		drop(guard);
		found
	})
	.await
	.map_err(|_| INVALID)?
	.ok_or(INVALID)
}
