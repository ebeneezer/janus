<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PostgreSQL indexer setup

Use a UTF-8 database with the existing Janus catalog and browse tables.
Only for an **empty** database, apply `catalog/0*.sql` in order, then
[browse/0*.sql](../browse/README.md), in one psql session with
`ON_ERROR_STOP=1`. Never rerun the initial build on a populated catalog.

Provision distinct roles `janusd_reader` and `janusd_indexer`. Limit access to
the catalog database from the server host. Give the writer CONNECT and TEMP.
Leave administration and the hive schema outside its grants. Keep the same
reader privileges used by the server before enabling indexing.

After a verified database backup, run these scripts once as the schema
owner, with the previous importer stopped.

1. Run `lookup.sql` outside a transaction. Check that the index is valid.
2. Run `projection.sql`. This takes brief exclusive locks to replace two
   materialized read tables with views over their existing data. Active block
   counts and tips resolve generations and archive positions on demand.
3. Apply `clocks.sql` with psql and ON_ERROR_STOP. This is also the upgrade
   path from 0.1.17. It adds one nullable column and populates it under
   the writer lock. Allow temporary disk space and time for the initial rollup.
4. Run `grants.sql`. Put nonsecret libpq parameters in database.indexer
   in the server TOML. Use the indexer password from the encrypted
   service identity. The current SQL
   transport uses a private LAN without TLS. Clients only use the daemon.

Before enabling Borg 2 on an existing catalog, apply [borg2.sql](borg2.sql) as the
catalog owner. This preserves existing values and allows unknown compressed
sizes. New catalogs already support these fields.

Enable the [server configuration](../../../packaging/systemd/indexer.md).
Whole archives commit as durable staging. Publication atomically switches
membership, tree, search and totals. Old metadata is retained. A saved
directory restore requires its original source inventory to remain available.
File pins require the selected occurrence. Disable indexing by setting
`enabled = false` and saving the file. The read views remain usable.

From `janusd/`, run `cargo test --release --locked --test linux -- --ignored indexer:: scale:: shrink::`.
The [Linux integration instructions](../../tests/linux/README.md) describe
the required tools. These tests use the central PostgreSQL server with dedicated test databases and
disposable Borg repositories.

## Folder metrics

Each totals row is keyed by origin and path. Files and bytes count the
merged tree once. Folder counts include the folder itself, except for the
synthetic root. The latest timestamp is the maximum archived modification
time among descendants, in nanoseconds. An empty subtree has no such time.

A publication applies signed size and count deltas. Affected directories
recompute their maximum from children, deepest first. Unchanged subtrees
supply cached maxima. This also handles a deleted maximum and handles
removals anywhere in the archive inventory. Only committed data is visible.

Repository size is the sum of logical root sizes across origins. The backup
date is the latest published archive end, falling back to its start time.
The index check time is separate. Validate with the `shrink::deleting_archives` integration test.

## Managed deletion

Managed repositories on Borg 1.4 and 2.0.0b25 use the same four functions.
On a new catalog, complete the indexer grants above first. On an existing
catalog, preserve all data and grants. Check the Borg 2 upgrade above where
applicable. If the functions are already installed, verify the grant.

As the trusted schema owner, run these scripts in order with `ON_ERROR_STOP=1`.

1. [erase_versions.sql](erase_versions.sql)
2. [erase_projection.sql](erase_projection.sql)
3. [erase_contents.sql](erase_contents.sql)
4. [erase_managed.sql](erase_managed.sql)

Before running the last script, replace `janusd_indexer` in its final
`GRANT EXECUTE` with the actual indexer role from this server’s
`database.indexer` connection. The owner needs read and delete access to
the catalog and browse tables and temporary table access. Only trusted
owners should have CREATE rights in either schema. These scripts install
functions without deleting records.

The indexer may call only the entry point, which checks the name and full
Borg ID under the indexer lock. The deletion transaction keeps attributes
used by another repository. Without the migration or an indexer connection,
Janus refuses permanent deletion before moving any data.
