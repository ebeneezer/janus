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
4. Run `grants.sql`. Supply a root-only libpq-style connection string through
   systemd `LoadCredential=indexer:/etc/janusd/indexer` or supply an
   encrypted credential with `LoadCredentialEncrypted=indexer:/etc/janusd/indexer.cred`. The current SQL
   transport uses a private LAN without TLS. Clients only use the daemon.

Enable the [server configuration](../../../packaging/systemd/indexer.md).
Whole archives commit as durable staging. Publication atomically switches
membership, tree, search and totals. Old metadata is retained. A saved
directory restore requires its original source inventory to remain available.
File pins require the selected occurrence. Disable indexing by setting
`enabled = false` and saving the file. The read views remain usable.

From `janusd/`, run `python3 -B tests/linux/indexer.py /absolute/path/to/janusd`
and repeat with `index_scale.py`. Both tests create private PostgreSQL clusters
and disposable Borg repositories. Run as a regular user with PostgreSQL
tools, Python, Borg 1.4 and OpenSSL on PATH.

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
The index check time is separate. Validate with tests/linux/shrink.py.
