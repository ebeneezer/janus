// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Action, Arc, Call, Definition, Meter, Remote, Result, Task, now};
use janusd::janus_telemetry::Telemetry;
pub(super) async fn execute(
	t: &Task,
	p: &Remote,
	m: Arc<Meter>,
	stats: Telemetry,
) -> Result<(Option<i64>, Option<super::Value>)> {
	let value = p.call(&Call::Open { id: t.id.clone() }).await?;
	let d: Definition = serde_json::from_value(value)?;
	if d.disabled || d.server != t.server || !d.valid(0) {
		return Err("Definition changed".into());
	}

	let anchor = t.run["anchor"].as_i64().unwrap_or_else(now);
	super::schedule::next(&d, anchor, now())?;
	if let Action::Backup { repo, paths } = &d.action {
		let changes = super::backup::send(p, repo, paths.clone(), m, stats, &t.id).await?;
		return Ok((super::schedule::next(&d, anchor, now())?, changes));
	}
	let Action::Restore { items, target } = &d.action else {
		unreachable!()
	};
	let claim = super::claims::Claim::reserve(target, items, &m).await?;
	let request = hyper::Request::post("/api/restore");
	let body = serde_json::to_vec(items)?;
	let stream = tokio::time::timeout(super::Duration::from_secs(90), p.stream(request, body))
		.await
		.map_err(|_| "Server did not respond in time.")?
		.map_err(|_| "Cannot reach the restore server.")?;
	match stream.status().as_u16() {
		200 => (),
		404 => return Err("Restore service unavailable for this Borg server.".into()),
		409 => return Err("Check snapshot, selection size and duplicate paths.".into()),
		504 => return Err("Timed out while looking up files in the catalog.".into()),
		_ => return Err("Cannot prepare the restore on the server.".into()),
	}
	let changes = super::receive::restore(stream, m, stats, target.clone()).await?;
	drop(claim);
	Ok((super::schedule::next(&d, anchor, now())?, changes))
}
