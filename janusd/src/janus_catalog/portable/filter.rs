// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Page, Query, Result};

impl Page<'_> {
	/// Match literal text against both folded documents.
	pub(super) fn matched(&self, sql: &mut Query) {
		let text = self.q.filter.to_lowercase();
		sql.push("(INSTR(e.doc,")
			.push_bind(&text)
			.push(")>0 OR INSTR(a.doc,")
			.push_bind(text)
			.push(")>0)");
	}

	/// Bind all predicates to one occurrence and its source archive.
	pub(super) fn scope(&self, sql: &mut Query) -> Result<()> {
		sql.push(
			" FROM j_entry e JOIN j_archive a ON a.rid=e.rid AND a.aid=e.aid
			JOIN j_gen g ON g.rid=e.rid AND g.aid=e.aid
			JOIN j_file x ON x.fid=e.fid
			WHERE e.rid=",
		)
		.push_bind(self.rid)
		.push(" AND g.generation=")
		.push_bind(self.generation);
		let Some(c) = &self.q.criteria else { return Ok(()) };
		for (field, v) in [("x.folded_label", &c.name), ("x.folded_path", &c.path)] {
			if let Some(s) = v {
				sql.push(" AND INSTR(")
					.push(field)
					.push(",")
					.push_bind(s.to_lowercase())
					.push(")=1");
			}
		}
		if let Some(id) = &c.archive {
			sql.push(" AND e.aid=").push_bind(id.to_ascii_lowercase());
		}
		for (field, v, unit) in [
			("(e.mode>>12)=", c.kind.map(i64::from), 1),
			("e.bytes>=", c.min, 1),
			("e.bytes<=", c.max, 1),
			("e.mtime>=", c.modified, 1_000_000),
			("e.mtime<", c.until, 1_000_000),
			("a.started>=", c.saved, 1000),
			("a.started<", c.before, 1000),
		] {
			if let Some(n) = v {
				sql.push(" AND ")
					.push(field)
					.push_bind(n.checked_mul(unit).ok_or("date overflow")?);
			}
		}
		Ok(())
	}
}
