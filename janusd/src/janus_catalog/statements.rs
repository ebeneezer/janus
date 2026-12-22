// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Request, Result, View};

// Compose only fixed SQL fragments. All user inputs use bind parameters.
pub(super) fn select(q: &Request) -> Result<String> {
	let sql = match q.view {
		View::Repositories | View::Clients | View::Status => return Err("unexpected inventory query".into()),
		View::Archives => include_str!("archives.sql"),
		View::Directory => include_str!("directory.sql"),
		View::Search if q.criteria.as_ref().is_some_and(|c| c.archive_only()) => include_str!("one_archive.sql"),
		View::Search if q.criteria.is_some() => include_str!("find.sql"),
		View::Search => include_str!("search.sql"),
		View::History => include_str!("history.sql"),
	};
	let sql = if matches!(q.view, View::Directory | View::Search) {
		include_str!("sizes.sql").replace("@PAGE@", sql)
	} else {
		sql.to_string()
	};
	Ok(sql
		.replace("@CONDITIONS@", include_str!("conditions.sql"))
		.replace("@ARCHIVED@", include_str!("archived.sql")))
}
