// SPDX-License-Identifier: GPL-3.0-or-later
//! Restart the event stream and its backoff together, keeping the status grace period.
#[cfg(any(target_os = "android", test))]
use {std::sync::LazyLock, tokio::sync::watch};

#[cfg(any(target_os = "android", test))]
static ROUTE: LazyLock<watch::Sender<()>> = LazyLock::new(|| watch::Sender::new(()));

/// Wake every existing subscription. New subscriptions start on the current network.
#[cfg(any(target_os = "android", test))]
pub(crate) fn reconnect() {
	ROUTE.send_replace(());
}

pub(super) async fn observe<F: Future<Output = ()>>(receive: impl Fn() -> F) {
	#[cfg(any(target_os = "android", test))]
	{
		let mut route = ROUTE.subscribe();
		loop {
			tokio::select! {
				biased;
				_ = route.changed() => {}
				_ = receive() => return,
			}
		}
	}
	#[cfg(not(any(target_os = "android", test)))]
	receive().await;
}

#[cfg(test)]
mod tests;
