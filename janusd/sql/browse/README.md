<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PostgreSQL browse projection

The numbered SQL files derive the browse tables from an existing populated
Borg metadata catalog in schema `catalog`. They do not read Borg repositories.
They assume the reference PostgreSQL 18 catalog and UTF-8 database, including
`current_archive`, block memberships and the published generation pointer.
These scripts are a one-time build, separate from the [incremental indexer](../indexer/README.md). Do not run them against an existing `janus_browse` schema.

On a fresh test catalog with a stable published inventory, run all nine
files in lexical order in one psql session as the schema owner. Reserve
space for projections, temporary sort files, WAL and clustering. Several
transactions span files and the complete build has multiple commits.

```sh
cat janusd/sql/browse/0*.sql | psql -X -v ON_ERROR_STOP=1
```

The final transaction checks subtree counts. Verify the snapshot against
the manifest and generation before granting the server reader access.
Grant schema usage and only the SELECT and function execution privileges
needed by `janusd/src/janus_catalog`. Keep the reader separate from the
owner and importer. Restrict the database connection to the server host.
The development SQL adapter currently uses a private LAN without database
transport encryption. Client-to-server catalog traffic uses mutual TLS.

The projection stores directory edges, latest archive references, search
fields, file counts, folder counts and logical bytes. The counts include
the selected folder itself, excluding synthetic roots. Individual pages
contain at most 100 entries. A client supplies its generation on later
requests. A different published generation requires a fresh selection.
A projection rebuild or an incremental publisher is required after changes
to the underlying catalog.
