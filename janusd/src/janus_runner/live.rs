// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Active, Arc, Meter, Remote, Result, Task, json, now};
use std::sync::atomic::Ordering::Relaxed;

pub(super) async fn launch(
	mut t: Task,
	p: Remote,
	live: Active,
	stats: janusd::janus_telemetry::Telemetry,
) -> Result<()> {
	let activity = crate::janus_activity::begin().await;
	let key = t.key();
	let run = json!({"state":"running","since":now(),"anchor":t.run["anchor"]});
	if !t.change(&p, run.clone()).await? {
		return Ok(());
	}
	t.run = run;
	let m = Arc::new(Meter::default());
	live.lock().unwrap().insert(key.clone(), m.clone());
	let watch = m.clone();
	let sampler = tokio::spawn(async move {
		loop {
			watch.sample();
			tokio::time::sleep(super::Duration::from_millis(500)).await;
		}
	});
	let job = super::worker::execute(&t, &p, m.clone(), stats).await;
	sampler.abort();
	let mut result = m.finish();
	let job = job.map(|(next, changes)| {
		if let Some(changes) = changes {
			result["changes"] = changes;
		}
		next
	});
	result["state"] = match job {
		Ok(Some(at)) => {
			result["due"] = json!(at);
			result["anchor"] = t.run["anchor"].clone();
			json!("waiting")
		}
		Ok(None) => json!("complete"),
		Err(_) if m.stop.load(Relaxed) => json!("stopped"),
		Err(e) => {
			tracing::warn!(%e,"task failed");
			result["error"] = json!(e.to_string().chars().take(120).collect::<String>());
			json!("failed")
		}
	};
	while t.change(&p, result.clone()).await.is_err() {
		tokio::time::sleep(super::Duration::from_secs(3)).await;
	}
	live.lock().unwrap().remove(&key);
	drop(activity);
	Ok(())
}
