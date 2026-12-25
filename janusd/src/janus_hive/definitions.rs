// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Call, Result, Value, session::Session, wire::valid_id};
mod query;

/// Validate task requests before dispatch to either store.
pub(super) async fn handle(db: &mut Session, host: &str, device: &str, op: Call) -> Result<Value> {
	match op {
		Call::Run { .. } => super::run::change(db, host, device, op).await,
		Call::Definitions { after } if after.is_empty() || valid_id(&after) => db.headers(host, device, &after).await,
		Call::Save {
			id,
			task,
			revision,
			activate,
		} if valid_id(&id) && task.server == host && task.valid(std::time::UNIX_EPOCH.elapsed()?.as_millis() as u64) => {
			super::changes::save(db, host, device, &id, task, revision, activate).await
		}
		Call::Toggle { id, revision, disabled } if valid_id(&id) => {
			super::toggle::toggle(db, host, device, &id, revision, disabled).await
		}
		Call::Open { id } if valid_id(&id) => db.task(host, device, &id).await,
		Call::Remove { id, revision } if valid_id(&id) => db.remove(host, device, &id, revision).await,
		_ => Err("invalid definition".into()),
	}
}
