// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Database, Result};
use tokio_postgres::GenericClient;

/// Return true only for an empty database. Do not adopt a different or partial schema.
pub(super) async fn inspect(c: &impl GenericClient, d: &Database, name: &str) -> Result<bool> {
	let row=c.query_one("WITH ns AS (SELECT oid,nspowner,nspname FROM pg_namespace
 WHERE nspname !~ '^pg_' AND nspname<>'information_schema')
 SELECT (SELECT datdba=current_user::regrole FROM pg_database WHERE datname=current_database()),
 NOT EXISTS (SELECT FROM ns WHERE nspname<>'public') AND NOT EXISTS
 (SELECT FROM pg_class WHERE relnamespace IN (SELECT oid FROM ns)) AND NOT EXISTS
 (SELECT FROM pg_proc WHERE pronamespace IN (SELECT oid FROM ns)),
 NOT EXISTS (SELECT FROM ns WHERE nspname<>'public' AND nspowner<>current_user::regrole)
 AND NOT EXISTS (SELECT FROM pg_class WHERE relnamespace IN (SELECT oid FROM ns) AND relowner<>current_user::regrole)
 AND NOT EXISTS (SELECT FROM pg_proc WHERE pronamespace IN (SELECT oid FROM ns) AND proowner<>current_user::regrole),
 to_regclass('janus_browse.snapshot') IS NOT NULL AND to_regclass('janus_browse.tip') IS NOT NULL AND to_regclass('catalog.repository') IS NOT NULL AND to_regclass('catalog.catalog_generation') IS NOT NULL AND to_regprocedure('catalog.erase_managed(text,bytea)') IS NOT NULL,
 to_regclass('hive.definition') IS NOT NULL AND to_regclass('hive.maintenance') IS NOT NULL AND to_regclass('hive.draft') IS NOT NULL AND to_regclass('hive.preference') IS NOT NULL",&[]).await?;
	let ok = |i: usize| row.get::<_, bool>(i);
	if ok(0) && ok(2) && (ok(1) || ((name != d.catalog || ok(3)) && (name != d.state || ok(4)))) {
		return Ok(ok(1));
	}
	Err("Unexpected database schema or owner. Check the configured databases.".into())
}
