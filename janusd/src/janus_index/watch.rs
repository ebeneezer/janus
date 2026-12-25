// SPDX-License-Identifier: GPL-3.0-or-later
use super::{CatalogStore, Postgres, Stage, Telemetry, clock, json, status::Status};
use crate::configuration::Server;
use tokio::time::Duration;

pub(super) async fn pass(c: &Server, state: &Status, stats: &Telemetry) {
	for (name, path) in &c.repositories {
		state.record(name, "checking", None);
		for attempt in 0..2 {
			let t = clock();
			let db = &c.database;
			let store: &dyn CatalogStore = if db.portable() {
				&super::portable::Portable(db)
			} else {
				&Postgres(db)
			};
			let Ok(_lease) = crate::janus_host::access(name).try_read_owned() else {
				state.record(name, "retry", None);
				break;
			};
			let work = store.reconcile(name, path, stats);
			match tokio::time::timeout(Duration::from_secs(7200), work)
				.await
				.unwrap_or_else(|e| Err(e.into()))
			{
				Ok(mut info) => {
					let rescan = info["rescan"] == true;
					let changed = info["changed"] == true;
					if rescan && !changed {
						if attempt == 0 {
							continue;
						}
						state.record(name, "retry", Some(info));
						break;
					}
					info["elapsed_ms"] = json!(t.elapsed().as_millis());
					if changed {
						crate::janus_hive::expiry::PUBLISHED.notify_one();
						tracing::info!(repo=%name,change=%info,"catalog published")
					} else {
						tracing::debug!(repo=%name,elapsed_ms=%info["elapsed_ms"],"catalog unchanged")
					}
					state.record(name, if rescan { "retry" } else { "ready" }, Some(info));
					if !rescan || attempt > 0 {
						break;
					}
				}
				Err(e) => {
					let pg = e
						.downcast_ref::<tokio_postgres::Error>()
						.and_then(|e| e.code())
						.map(|c| c.code());
					let cause = super::reason::code(&e);
					tracing::warn!(repo=%name,sqlstate=pg,cause,"index not published");
					stats.record(Stage::SqlImport, t.elapsed(), 0, 0, true);
					state.record(name, "retry", Some(json!({"sqlstate":pg,"reason":cause})));
					break;
				}
			}
		}
	}
}
