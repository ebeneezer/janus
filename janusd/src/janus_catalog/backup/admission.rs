// SPDX-License-Identifier: GPL-3.0-or-later
use super::Code;
use axum::http::HeaderMap;
use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, LazyLock, Mutex},
};
use tokio::sync::OwnedMutexGuard;
type Lock = Arc<tokio::sync::Mutex<()>>;
static LOCKS: LazyLock<Mutex<HashMap<PathBuf, Lock>>> = LazyLock::new(Default::default);

/// Only an explicit probe may get a busy response. All other uploads queue as before.
pub(super) async fn reserve(path: &Path, headers: &HeaderMap) -> Result<OwnedMutexGuard<()>, Code> {
	let lock = LOCKS.lock().unwrap().entry(path.to_owned()).or_default().clone();
	if headers.get("Prefer").is_some_and(|v| v == "wait=0") {
		return lock.try_lock_owned().map_err(|_| Code::LOCKED);
	}
	Ok(lock.lock_owned().await)
}

/// Defer inventory until the admitted import requests a fresh pass.
pub(crate) fn writing(path: &Path) -> bool {
	LOCKS
		.lock()
		.unwrap()
		.get(path)
		.is_some_and(|lock| lock.try_lock().is_err())
}

#[tokio::test]
async fn contention_is_scoped_and_legacy_uploads_queue() {
	let path = Path::new("a");
	let mut probe = HeaderMap::new();
	probe.insert("Prefer", "wait=0".parse().unwrap());
	let first = reserve(path, &probe).await.unwrap();
	assert!(writing(path));
	assert_eq!(reserve(path, &probe).await.unwrap_err(), Code::LOCKED);
	assert!(reserve(Path::new("b"), &probe).await.is_ok());
	let legacy = HeaderMap::new();
	let mut queued = std::pin::pin!(reserve(path, &legacy));
	assert!(futures_util::poll!(&mut queued).is_pending());
	drop(first);
	assert!(queued.await.is_ok());
	assert!(reserve(path, &probe).await.is_ok());
}
