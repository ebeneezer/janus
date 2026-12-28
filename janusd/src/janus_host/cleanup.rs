// SPDX-License-Identifier: GPL-3.0-or-later
//! Daily server check, independent of archive pruning and the client poll loop.
use super::{disk::File, save};
use chrono::Utc;
use tokio::time::{Duration, sleep};

const DAY: i64 = 86_400_000;

fn until_midnight(now: i64) -> u64 {
	(DAY - now.rem_euclid(DAY)) as u64
}

pub(super) async fn daily() {
	loop {
		sleep(Duration::from_millis(until_midnight(Utc::now().timestamp_millis()))).await;
		let activity = crate::janus_activity::begin().await;
		let guard = save::WRITER.lock().await;
		if let Err(e) = check().await {
			tracing::warn!(%e, "completed task cleanup deferred");
		}
		drop((guard, activity));
	}
}

async fn check() -> Result<(), crate::BoxError> {
	let cfg = File::load()?.cfg;
	let days = cfg.backup.completed_task_days;
	if days == 0 || cfg.database.backend.is_none() {
		return Ok(());
	}
	let now = Utc::now().timestamp_millis();
	let removed = crate::janus_hive::maintenance::completed(&cfg, now, now - i64::from(days) * DAY).await?;
	tracing::info!(removed, days, "completed task cleanup");
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::configuration::Server;

	#[test]
	fn once_at_midnight_utc() {
		assert_eq!(until_midnight(2 * DAY), DAY as u64);
		assert_eq!(until_midnight(DAY - 1), 1);
		assert_eq!(until_midnight(DAY + 1), (DAY - 1) as u64);
	}

	#[test]
	fn whole_days_off_by_default() {
		let parse = |days: &str| Server::parse(&format!("name='one'\n[backup]\n{days}"));
		assert_eq!(parse("").unwrap().backup.completed_task_days, 0);
		for (value, valid) in [
			("0", true),
			("1", true),
			("3650", true),
			("3651", false),
			("-1", false),
			("1.5", false),
		] {
			assert_eq!(parse(&format!("completed_task_days={value}")).is_ok(), valid);
		}
	}
}
