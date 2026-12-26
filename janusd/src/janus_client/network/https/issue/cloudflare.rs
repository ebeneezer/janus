// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Result, transport::Transport};
use tokio::{sync::oneshot, task::JoinHandle, time::sleep};
mod api;
mod propagation;

/// Cancellation also releases the cleanup worker.
pub(super) struct Record(oneshot::Sender<()>, JoinHandle<()>);
impl Record {
	/// Await an explicit delete before finalizing.
	pub(super) async fn finish(self) {
		drop(self.0);
		if self.1.await.is_err() {
			tracing::error!("DNS-01 cleanup worker failed")
		}
	}
}

/// Keep ownership of the exact record ID in an independent worker, even during cancellation.
pub(super) async fn present(host: &str, zone: &str, token: &str, value: String) -> Result<Record> {
	let name = format!("_acme-challenge.{host}");
	let mut api = api::Zone::new(zone, token)?;
	let data = serde_json::json!({"type":"TXT","name":name,"content":format!("\"{value}\""),"ttl":60});
	let (ready, created) = oneshot::channel();
	let (stop, release) = oneshot::channel();
	let task = tokio::spawn(async move {
		if let Err(error) = api.create(data).await {
			let _ = ready.send(Err(error));
			return;
		}
		let _ = ready.send(Ok(()));
		let _ = release.await;
		for delay in [0, 2, 8] {
			sleep(Duration::from_secs(delay)).await;
			if api.delete().await.is_ok() {
				return;
			}
		}
		tracing::error!("Could not remove DNS-01 record after three attempts");
	});
	let record = Record(stop, task);
	created.await??;
	if let Err(error) = propagation::wait(&name, &value).await {
		record.finish().await;
		return Err(error);
	}
	Ok(record)
}
