// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CatalogStore, Postgres, Stage, Telemetry, clock, json, status::Status};
use crate::configuration::Server;
use tokio::time::{Duration, sleep};

/// Schedule serial passes without holding up HTTP startup.
pub fn start(c: &Server, stats: &Telemetry) -> Status {
	let cfg = &c.indexer;
	let s = Status::new(cfg.enabled, cfg.interval_seconds);
	if !cfg.enabled {
		return s;
	}
	let state = s.clone();
	let repos = c.repositories.clone();
	let stats = stats.clone();
	let interval = Duration::from_secs(cfg.interval_seconds);
	tokio::spawn(async move {
		loop {
			let start = clock();
			for (name, path) in &repos {
				state.record(name, "checking", None);
				for attempt in 0..2 {
					let t = clock();
					let work = Postgres.reconcile(name, path, &stats);
					match tokio::time::timeout(Duration::from_secs(7200), work)
						.await
						.unwrap_or_else(|e| Err(e.into()))
					{
						Ok(mut info) => {
							if info["rescan"] == true {
								if attempt == 0 {
									continue;
								}
								state.record(name, "retry", Some(info));
								break;
							}
							let changed = info["changed"] == true;
							info["elapsed_ms"] = json!(t.elapsed().as_millis());
							state.record(name, "ready", Some(info));
							if !changed || attempt > 0 {
								break;
							}
						}
						Err(e) => {
							let pg = e
								.downcast_ref::<tokio_postgres::Error>()
								.and_then(|e| e.code())
								.map(|c| c.code());
							tracing::warn!(repo=%name,sqlstate=pg,"index not published");
							stats.record(Stage::SqlImport, t.elapsed(), 0, 0, true);
							state.record(name, "retry", Some(json!({"sqlstate":pg})));
							break;
						}
					}
				}
			}
			sleep(interval.saturating_sub(start.elapsed()).max(Duration::from_secs(1))).await;
		}
	});
	s
}
