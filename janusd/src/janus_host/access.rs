// SPDX-License-Identifier: GPL-3.0-or-later
use std::{
	collections::HashMap,
	sync::{Arc, LazyLock, Mutex, Weak},
};
use tokio::sync::RwLock;

type Map = HashMap<String, Weak<RwLock<()>>>;
static ACCESS: LazyLock<Mutex<Map>> = LazyLock::new(Default::default);

/// Share an access lease between active streams. Removal requires exclusive access.
pub(crate) fn access(name: &str) -> Arc<RwLock<()>> {
	let mut m = ACCESS.lock().unwrap();
	if let Some(lock) = m.get(name).and_then(Weak::upgrade) {
		return lock;
	}
	m.retain(|_, lock| lock.strong_count() > 0);
	let lock = Arc::new(RwLock::new(()));
	m.insert(name.to_owned(), Arc::downgrade(&lock));
	lock
}
