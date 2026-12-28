// SPDX-License-Identifier: GPL-3.0-or-later
//! Coordinate work and automatic restarts within this daemon.
use tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

static ACTIVITY: RwLock<()> = RwLock::const_new(());

/// Hold through completion, including cancellation and result publication.
pub(crate) async fn begin() -> RwLockReadGuard<'static, ()> {
	ACTIVITY.read().await
}

/// Reserve an idle daemon for activation without queuing ahead of jobs.
pub(crate) fn try_update() -> Option<RwLockWriteGuard<'static, ()>> {
	ACTIVITY.try_write().ok()
}
