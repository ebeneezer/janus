<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus data model

Version: 0.9.0
Status: ENTWURF (draft for review, supersedes draft 0.8.0)

The [network trust decision](../decisions/0001-network-trust.md) is accepted for the first release.

## 1. Relational catalog

### 1.1 Network, server and repository

A Janus network is one trust domain. Record enrolled devices by stable ID,
profile, public identity, enrollment time and revocation state. Each active
client has access to all servers in this network. Keep separate networks
in independent catalogs with distinct credentials. No per-user, host or
repository grant tables are required. See ARCHITECTURE §11.

One server is one root in the forest. A host can run several servers.
Configure the Borg series on each server (`1` for 1.4.x, `2` for 2.x).
A repository refers to the server and has its own verified Borg identity,
location, optional credential reference and published manifest pointer.
Keep repository configuration on its owning server. Never infer the series
from a stored path or assume that two repositories with the same name
are identical. Require explicit assignment for legacy records.

### 1.2 Archives and origins

An origin describes a backup source within a repository. Retain the
reported host bytes. Use a stable source identity when available.
An archive is uniquely identified by repository and Borg archive ID.
Retain its name, source, author, comment, start and end, reported counts,
original and compressed sizes, checkpoint flag and extra metadata.
Names can repeat. Store the exact Borg IDs needed for restore.

### 1.3 Files and occurrences

| Relation | Identity and data |
|---|---|
| file_path | Origin and full path bytes, with an indexed parent lookup |
| file_version | Path, attribute set, optional payload, stored size, mtime, ctime, atime, birthtime and link source |
| attributes | Mode and type, UID, GID, user and group bytes, flags, device, hard-link metadata, part, ACLs and any unrecognized fields |
| xattr | Attribute set, name bytes and value bytes |
| payload | Repository, number of chunks, size and compressed size when reported |
| extent | Payload, ordered position and referenced chunk |
| chunk | Repository, Borg chunk ID and size metadata |
| item_block | Origin, Borg metadata reference or boundary record, valid byte range and item count |
| member | Block, record ordinal and file version |
| archive_block | Archive, first ordinal and referenced block |

Every occurrence in every archive must be recoverable in order, even for
unchanged files. A file generation is an archive occurrence, including its
ordinal. Sharing an existing block preserves all occurrences. Borg owns
content deduplication. Never read file bodies to build this catalog.

Use byte-exact keys independent of case, display encoding and Unicode
normalization on the development host. Preserve missing values separately
from zero, raw nanoseconds, extended attributes and unknown Borg fields.
Keep opaque fields in their original binary representation. A lossy CLI
path is marked inexact and must never be used for an exact restore.

History joins path, version, membership, block placement and archive.
Order the latest occurrence by archive time, then stable archive ID and
ordinal. A file's mtime is not its archive rank. Use indexed path lookup,
ordered member and archive traversal, and bounded directory pages.

### 1.4 Published catalog generations

A catalog generation is an immutable inventory for one repository.
Store a manifest identifier, a generation ID and its archive membership.
Only the published pointer determines which complete inventory readers see.
Keep checkpoints separate from the normal tree. Retain generations needed
by active readers or jobs. A catalog generation and a file generation are
distinct concepts.

### 1.5 Jobs and job items

Persist job ID, initiating device, destination client, operation, state,
timestamps, parameters, progress and result. A restore may span repositories of a single server and has exactly one target.
Each restore item pins the repository, catalog generation, archive ID,
path version and occurrence. Validate membership and archive availability
before execution. A missing archive causes an explicit error. Never
substitute a newer version. Local filesystem rules apply on the target.

## 2. Storage interfaces

### 2.1 Representation

Client settings and definitions use bounded JSON records with a schema version.
Expose 64-bit IDs and sizes as decimal strings to browser clients and
preserve arbitrary bytes reversibly. Use binary batches for bulk import.

### 2.2 Device and server records

Use the separate [administrative schema](../../janusd/sql/state.sql) on
each server. Device profiles in `hive.preference` replicate by revision
and issuer. The owning server stores `hive.draft` and `hive.definition`
per device. The taskbar header and definition are written together.
File pins identify the archive and ordinal. Directory selections retain
a catalog snapshot and origin. Saved definitions carry no execution
authority. See [device state](../decisions/0003-client-state.md).

### 2.3 Catalog operations

The typed Rust interface provides published inventory, begin or resume
build, append batch, validate, publish, abort, page, search, history and pin
resolution. Database-specific SQL remains inside the adapter. Use separate
bounded reader and writer resources. No HTTP import service is required.

### 2.4 Runtime cache

Scope cached pages and cursors by generation. Reopen pinned items by
persistent IDs. Use leases, bounded memory and eviction per ARCHITECTURE §6.

### 2.5 Bootstrap

Load settings for the authenticated device from the configured server.
Use defaults only for a new profile. The client has no persistent SQL
store or TOML file.

For automatic recovery, the future runner also needs server-owned
registration state for recurring tasks. Retain the logical client binding,
enabled state, schedule anchor and last run outcome per task. Preserve
the distinction between a saved definition and an enabled task. These
fields are planned additions to the current definition store.

## 3. Background reconciliation

### 3.1 Incremental import

1. Read the last published manifest from SQL. Obtain a coherent local Borg
   inventory. Skip unchanged inventories. Compare complete archive ID sets
   on change. An incomplete or failed listing cannot imply any removals.
2. Reference unchanged archive IDs. Index new IDs, including replacements
   and late arrivals. Exclude removed IDs from the next inventory. Initial
   setup imports the full inventory once. Reuse valid metadata blocks.
   Decode cross-block items in context, validating byte boundaries and counts.
3. Stream bounded batches into isolated staging. Resolve existing paths by
   origin and full path bytes. Insert missing paths and link archive
   occurrences. Record the source revision and durable progress together
   so a retry is idempotent. Discard incompatible partial work.
4. Verify reference integrity, item counts and source identity. Publish
   membership and advance the manifest pointer atomically only if the
   prior pointer still matches. Roll back a failed publication. A competing
   writer must reconcile again. Recheck Borg after publishing to catch
   concurrent changes. Coalesce triggers and serialize writers per repository.
5. Readers stay on one complete snapshot throughout a query. Retain the
   previous publication on interruption or failure. Report an empty initial
   build separately from a genuinely empty repository. Keep jobs and
   browsing on other servers independent.

Measure detection delay separately from read, decode, path resolution,
SQL load, validation and commit. Aim for roughly 10–20 seconds from detection
to visibility for typical nightly changes. Also measure foreground latency
during updates. Include large and small deltas, cache state, external prune,
repeated notifications, interruptions and concurrent readers in tests.

## 4. SQL adapters

PostgreSQL uses binary COPY FROM STDIN with set-based operations.
Other SQL engines
may choose their own bulk protocol. Test identical occurrence history,
pagination, rollback, publication, restore pins and byte fidelity on every
adapter. Store UTC instants and retain raw Borg time precision. Keep schema
migrations versioned. The selected backend applies to every connection of one
server. Its single technical login owns the catalog and state databases and
their objects. The server creates missing databases and initializes empty
schemas from its embedded definitions. Never replace an unrelated database.

Changes require review and approval before implementation.
