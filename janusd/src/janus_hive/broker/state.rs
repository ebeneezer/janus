// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Retire the previous publisher even if old HTTP connections are still draining.
pub(super) fn start(c: &Server, workers: &mut tokio::task::JoinSet<()>) -> super::super::Result<Shared> {
	static LAST: Mutex<Weak<Broker>> = Mutex::new(Weak::new());
	let clients = devices::load(c, None)?
		.iter()
		.filter(|(_, d)| !d.replica)
		.map(|(n, d)| (d.id.clone(), n.clone()))
		.collect();
	let mut peers = BTreeMap::new();
	for (name, addr) in &c.replicas {
		peers.insert(name.clone(), Remote::new(*addr, tls::outbound(c, name)?, None));
	}
	let b = Arc::new(Broker {
		clients,
		peers,
		book: Mutex::new(Some(Book::default())),
		changed: Notify::new(),
		own: watch::Sender::new(Some(vec![])),
	});
	let mut last = LAST.lock().unwrap();
	if let Some(old) = last.upgrade() {
		*old.book.lock().unwrap() = None;
		old.own.send_replace(None);
	}
	feed::browsers(vec![]);
	*last = Arc::downgrade(&b);
	for (name, peer) in &b.peers {
		workers.spawn(replica::listen(b.clone(), name.clone(), peer.clone()));
	}
	workers.spawn(expire(b.clone()));
	Ok(b)
}
async fn expire(b: Shared) {
	loop {
		let Ok(next) = b.edit(|book| book.next()) else { return };
		if let Some(end) = next {
			let _ = tokio::time::timeout_at(end, b.changed.notified()).await;
		} else {
			b.changed.notified().await;
		}
	}
}
