// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Changes, Count, Hashed, Meter, Result, Snapshot, Write};
pub(super) fn seal(
	mut out: Hashed<impl Write>,
	m: &Meter,
	actual: Count,
	mut plan: Snapshot,
	mut report: Changes,
) -> Result<Option<serde_json::Value>> {
	while let Some((path, old)) = plan.current() {
		m.check()?;
		report.record(path, Some(old), None, false);
		plan.next();
	}
	m.check()?;
	if actual.items == 0 {
		return Err("All backup sources disappeared.".into());
	}
	out.write_all(&0u32.to_be_bytes())?;
	let (mut out, digest) = out.finish();
	out.write_all(&actual.items.to_be_bytes())?;
	out.write_all(&actual.bytes.to_be_bytes())?;
	out.write_all(&digest)?;
	out.write_all(b"DONE")?;
	out.flush()?;
	m.sent(actual.bytes);
	Ok(report.finish(plan.count.bytes))
}
