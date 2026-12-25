<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PostgreSQL indexer setup

New installations use [automatic backend setup](../../../packaging/systemd/configuration.md#database-backend).
The server embeds the catalog, browse and indexer SQL. A single login
owns its databases, schemas and objects. Keep SQL access on a protected
network or local socket. Never replay the initialization on a populated catalog.

For an older catalog, verify its backup and pause writers before applying
any missing upgrades. Check lookup.sql, projection.sql and clocks.sql in order.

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
New catalogs include all four functions. Check existing catalogs before
enabling managed deletion. If required, run these scripts as the server
database owner in order with `ON_ERROR_STOP=1`.

1. [erase_versions.sql](erase_versions.sql)
2. [erase_projection.sql](erase_projection.sql)
3. [erase_contents.sql](erase_contents.sql)
4. [erase_managed.sql](erase_managed.sql)

Janus calls the entry point, which checks the name and full
Borg ID under the indexer lock. The deletion transaction keeps attributes
used by another repository. Without the migration,
Janus refuses permanent deletion before moving any data.
