// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Active, Arc, Call, Duration, Remote, Result, Task, now};
use janusd::janus_telemetry::Telemetry;
use tokio::sync::{Notify, Semaphore};
static SLOTS: Semaphore = Semaphore::const_new(8);

pub(super) async fn listen(name: String, (p, wake): (Remote, Arc<Notify>), live: Active, stats: Telemetry) {
	let boot = now();
	loop {
		let ms = scan(&name, &p, &live, &stats, boot).await.unwrap_or(10000);
		let _ = tokio::time::timeout(Duration::from_millis(ms), wake.notified()).await;
	}
}

async fn scan(name: &str, p: &Remote, live: &Active, stats: &Telemetry, boot: i64) -> Result<u64> {
	let mut next = i64::MAX;
	let mut after = String::new();
	loop {
		let page = p.call(&Call::Definitions { after: after.clone() }).await?;
		let rows: Vec<Task> = serde_json::from_value(page)?;
		let more = rows.len() == 50;
		for row in rows {
			after = row.id.clone();
			if row.server != name
				|| row.disabled
				|| !matches!(row.kind.as_str(), "restore" | "backup")
				|| live.lock().unwrap().contains_key(&row.key())
			{
				continue;
			}
			if row.run["state"] == "running" && row.run["since"].as_i64().is_some_and(|x| x < boot) {
				row.change(
					p,
					serde_json::json!({"state":"failed","error":"Interrupted. Check destination before retrying."}),
				)
				.await?;
				continue;
			}
			if row.run["state"] != "waiting" {
				continue;
			}
			let Some(due) = row.run["due"].as_i64() else { continue };
			if due > now() {
				next = next.min(due);
				continue;
			}
			let Ok(permit) = SLOTS.try_acquire() else {
				return Ok(2000);
			};
			let p = p.clone();
			let live = live.clone();
			let stats = stats.clone();
			tokio::spawn(async move {
				if let Err(e) = super::live::launch(row, p, live, stats).await {
					tracing::warn!(%e,"cannot acquire run")
				}
				drop(permit);
			});
		}
		if !more {
			return Ok((next - now()).clamp(0, 2000) as u64);
		}
	}
}
