// SPDX-License-Identifier: GPL-3.0-or-later
//! Exactly one check in flight. UI changes reschedule the next deadline.
use super::{Result, github, handoff, version};
use tokio::{
	sync::watch::Receiver,
	time::{Duration, Instant, sleep_until, timeout},
};

/// Run on the installed daemon, including before Hive enrollment.
pub(crate) fn schedule(mut interval: Receiver<u64>) {
	if !super::service::same(
		std::path::Path::new("/proc/self/exe"),
		std::path::Path::new("/opt/janusd/janusd"),
	)
	.unwrap_or(false)
	{
		return;
	}
	tokio::spawn(async move {
		let mut seconds = *interval.borrow_and_update();
		tracing::info!(seconds, "internal update scheduler started");
		let mut first = true;
		tokio::time::sleep(Duration::from_secs(30)).await;
		loop {
			match check(first).await {
				Ok(()) => first = false,
				Err(e) => tracing::warn!(%e,"update check deferred"),
			}
			let last = Instant::now();
			loop {
				tokio::select! {
				_=sleep_until(last+Duration::from_secs(seconds))=>break,
				Ok(()) = interval.changed() => {
				seconds = *interval.borrow_and_update();
				tracing::info!(seconds,"update interval changed");
				}
				}
			}
		}
	});
}
async fn check(first: bool) -> Result<()> {
	let active = version::number(env!("CARGO_PKG_VERSION"))?;
	if let Some((number, tag)) = timeout(Duration::from_secs(15), github::latest(active, 0)).await?? {
		return handoff::send(number, Some(&tag)).await;
	}
	if first {
		handoff::send(active, None).await?;
		tracing::info!("GitHub release checked and local installer ready");
	}
	Ok(())
}
