// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[tokio::test]
async fn every_subscriber_sees_latest_revision() {
	let (tx, _) = watch::channel(1);
	let mut a = Box::pin(wait(&tx, 1));
	let mut b = Box::pin(wait(&tx, 1));
	assert!(futures_util::poll!(&mut a).is_pending());
	assert!(futures_util::poll!(&mut b).is_pending());
	tx.send_replace(2);
	tx.send_replace(3);
	let both = timeout(Duration::from_secs(1), async { tokio::join!(a, b, wait(&tx, 1)) })
		.await
		.unwrap();
	assert_eq!((both.0.0, both.1.0, both.2.0), (3, 3, 3));
}
