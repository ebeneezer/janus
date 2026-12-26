// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::time::{Duration, timeout};

#[tokio::test]
async fn roaming_wakes_all_streams_and_backoff() {
	let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
	let start = |id| {
		let tx = tx.clone();
		tokio::spawn(async move {
			observe(|| async {
				tx.send(id).unwrap();
				if id == 1 {
					std::future::pending::<()>().await;
				} else {
					tokio::time::sleep(Duration::from_secs(15)).await;
				}
			})
			.await;
		})
	};
	let tasks = [start(1), start(2)];
	for attempt in 0..3 {
		if attempt > 0 {
			reconnect();
			reconnect();
		}
		let mut seen = [0; 2];
		for id in &mut seen {
			*id = timeout(Duration::from_secs(2), rx.recv()).await.unwrap().unwrap();
		}
		seen.sort();
		assert_eq!(seen, [1, 2]);
		assert!(rx.try_recv().is_err());
	}
	for task in tasks {
		task.abort();
	}
}

#[test]
fn authenticated_reconnect_refreshes_even_unchanged_series() {
	let h = crate::janus_hive::Hub::default();
	let mut changes = h.revision.subscribe();
	h.report("test", Some("2".into()), false);
	changes.borrow_and_update();
	h.report("test", Some("2".into()), false);
	assert!(!changes.has_changed().unwrap());
	h.report("test", Some("2".into()), true);
	assert!(changes.has_changed().unwrap());
	assert_eq!(h.availability.read().unwrap()["test"].as_deref(), Some("2"));
}
