// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep a single listener and Hive subscription across scene reconnections.
use crate::{BoxError, local, photo};
use objc2::rc::Retained;
use objc2_foundation::{
	NSHomeDirectory, NSMutableURLRequest, NSNumber, NSString, NSURL, NSURLIsExcludedFromBackupKey, ns_string,
};
use std::{path::PathBuf, sync::OnceLock};
use tokio::runtime::{Builder, Runtime};

type Client = (Runtime, String, String);

fn start() -> Result<Client, BoxError> {
	let dir = PathBuf::from(NSHomeDirectory().to_string()).join("Library/Application Support/Janus");
	std::fs::create_dir_all(&dir)?;
	let folder = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(dir.to_str().ok_or("invalid path")?), true);
	// SAFETY: Foundation requires an NSNumber boolean for this directory resource key.
	unsafe { folder.setResourceValue_forKey_error(Some(&NSNumber::numberWithBool(true)), NSURLIsExcludedFromBackupKey) }
		.map_err(|_| "cannot exclude device credentials from backup")?;
	let rt = Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
	let (host, token) = rt.block_on(local::start(dir.join("janusd.toml"), photo::attach))?;
	Ok((rt, host, token))
}

pub(super) fn request() -> Option<Retained<NSMutableURLRequest>> {
	static CLIENT: OnceLock<Option<Client>> = OnceLock::new();
	let (_, host, token) = CLIENT.get_or_init(|| start().ok()).as_ref()?;
	let url = NSURL::URLWithString(&NSString::from_str(&format!("http://{host}/")))?;
	let req = NSMutableURLRequest::requestWithURL(&url);
	req.setValue_forHTTPHeaderField(Some(&NSString::from_str(token)), ns_string!("X-Janus-Start"));
	Some(req)
}
