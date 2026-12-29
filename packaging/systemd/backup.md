<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Backups

## Backup stream compression

Open **Client settings → Backup → Stream compression** on the Linux machine
that reads the source files. Select **Off**, **LZ4** or **Zstandard** (level 1,
the default). The client saves the choice in its existing TOML as
`stream_compression` with the value `none`, `lz4` or `zstd`. Each backup
reads the setting once before its initial scan. A change needs no restart.

Compression applies to the backup upload before TLS encryption. The receiver
decompresses the stream before validation and Borg import. Both endpoints must
speak JNB4. Wait for both to update before starting a backup. The archive format,
Borg compression, restore path and existing archives stay unchanged. Android
does not run local backup jobs.

LZ4 favors low CPU cost. Try Off for media or encrypted input if compression
costs more time than it saves. In either compressed mode Janus sends a block
literally when encoding would not shrink it. The client still reads all selected
regular data on each run. Progress and rate refer to source bytes.

During an LZ4 or Zstandard upload, the task ribbon and expanded statistics show
the cumulative compression factor. Janus adds the fraction of payload bytes
saved to 1.00. Sending 90 MB of 100 MB displays 1.10. Literal blocks count at
full size. The calculation excludes block headers, HTTP, TLS and Borg storage
compression. The value appears after the first block and is local to the run.

### JNB4 upload format

A single byte selects the encoding for this upload. Zero carries the original
logical stream directly, one selects LZ4 blocks and two selects Zstandard frames.
Each block in either compressed mode has two big-endian 32-bit lengths, original
then stored, followed by the stored bytes. Both lengths must be positive and
the stored length cannot exceed the original length. The maximum original block
is 131072 bytes. Equal lengths denote literal data. Blocks decode independently.
The logical stream begins with JNB4. Its SHA-256, counters, DONE marker and clean
end of the HTTP body must all verify before the server completes the import.

## Client and server setup

Every registered Borg 1.4 or Borg 2.0.0b25 repository accepts backups from every enrolled
client. The server resolves a name using the current repositories table in
its TOML. There is no separate destination list or per-repository switch.
The writer verifies the Borg ID before committing. Only the server receives
the passphrase through the borg-pass credential.

Rust validates the framed upload and streams a PAX tar to the selected
Borg CLI. The janus-v1: archive comment carries the source device name.
Borg 1.4 rounds PAX timestamps. Janus also preserves nanoseconds in the
JANUS.ns. user field and restores them through the catalog. Numeric uid and
gid remain authoritative. Native Borg output shows the import host and
the marker. The Borg 2 CLI adapter is experimental. The Janus indexer and web backups support Borg 2.0.0b25.

On Linux the service needs writable mounts for the repository directories
and a persistent Borg cache. Preserve access for existing Borg writers.
Use the cache directory set by [storage] in the server TOML.
Keep an independent copy of the encrypted key for each repository.

On the client set backup_roots in the client TOML to a colon-separated list of absolute
source roots. Keep service file permissions consistent with that scope.

Choose Backup, select sources and optionally name the task. **Start now**
saves and activates it in a single transaction. **Schedule backup** queues
it for the chosen first run. A plain save, edit or copy never starts a job.
The client streams regular files, directories and symbolic links over the
authenticated connection. Numeric ownership, mode and modification time
are archived. Stable regular-file hard links share one payload. Borg 2
imports aliases as separate files sharing chunks. The job reports this.
On Linux a symlink carries its original target bytes, including dangling,
cyclic and absolute targets. The sender never opens the target.
FIFOs and devices carry metadata only, including device major and minor.
Sockets are ignored. JNB4 checks the receiver before sending data.
Use 0.1.88 on both ends. Supported user.* attributes on regular files and
directories travel in PAX with Borg 2. Unsupported attributes, including
ACLs, are reported when detected. Quiesce writers or
use a snapshot for consistent backups of mutable data.

Uploads to a repository are serialized. The server waits for both the
end marker and a clean HTTP end before publishing, then wakes the indexer.
If the connection drops during the final commit, check the archive list
before retrying. The button next to the indexer timer requests a new pass.

## Managed storage

For Borg 1.4 and 2.0.0b25, prepare the [storage directories and credentials](configuration.md#storage-and-database-settings).
On a new server, leave `[repositories]` and `[repository_ids]` empty until
Janus creates the first repository. On an existing server, keep all paths
and IDs. Creating a repository leaves existing repositories unchanged.
Never point `repository_root` at an existing repository collection.
Install the [managed deletion functions](../../janusd/sql/indexer/README.md#managed-deletion)
in each catalog using that server's indexer role for the grant.

Select the server, choose **+** in **Repositories**, enter an unused name
and confirm with the check mark. Janus uses the server's `borg-pass`
credential and chooses the command for its installed Borg version.

| Borg | Creation and encryption |
| --- | --- |
| 1.4.x | `init` with `repokey-blake2` |
| 2.0.0b25 | `repo-create` with AES256-OCB, SHA-256 IDs and `repokey` |

Janus checks the exported key against the repository ID, saves the encrypted
`<name>.key` under `key_exports` with mode 0600 and registers the path
and full ID in the server TOML. Keep an independent recovery copy. A retained
key blocks reuse of that name. Check the repository and key before retrying
an interrupted registration.

Remove task references first. Confirming permanent deletion removes every
archive, the local key export and the matching catalog entries. The server
validates the repository ID and requires exclusive access. Reuse the name
after deletion succeeds. Refresh an older client before confirming.
The server verifies the target before confirming Borg delete (1.4) or repo-delete (2). Check catalog and exported key if cleanup fails after Borg succeeds.

For existing repositories set storage.existing_root and provide a writable
parent with a private .janus-trash directory. These repositories and items
already in Trash retain the previous expiry policy. The server checks expiry
on startup and hourly. The default is 30 days. Zero suspends automatic expiry.
Previously retained exports and catalog names require separate verification.

## Server maintenance

Open the server gear and expand Repository maintenance. All three values
use whole days from 0 through 3650. The existing backup.prune_days is the
retention window. Set backup.prune_interval_days to schedule pruning.
Both values must be positive for automatic deletion. Older settings only
supply the retention window. Explicitly set the interval after upgrading.
Use backup.compact_days for independent space reclamation. Zero disables
that schedule. An interval starts on activation or change and survives
restart. At most one missed run per schedule is claimed on recovery.
A failed run remains visible until the next attempt.

On an existing state database apply just the idempotent hive.maintenance
table and grant at the end of janusd/sql/state.sql as owner. Adjust the
grant for site-specific role names. Never reinitialize a populated database.
A missing schema prevents scheduling. No cron service is required.

Verify all repository_ids and filesystem rights with janusd --check-prune.
Keep an independent recovery key. Manual janusd --prune still requires a
positive retention period. Borg 1.4 keeps at least one archive per repository.
Borg 2.0.0b25 retains a fallback per archive name and host. Check grouping
before enabling pruning on a repository with several sources.
New Borg 2 series use a stable name per peer and task. Older archive names stay unchanged.
When both schedules are due, pruning precedes compaction. Each keeps its own deadline.

Compact now uses threshold zero on the saved server. Scheduled compaction
uses Borg defaults. Neither operation triggers pruning. The report shows Borg completion without estimating freed bytes.
New repositories have no append-only flag enabled. A legacy append-only
repository is reported as skipped. Borg 2 compaction ends undelete recovery.

During source selection the client previews regular-file bytes before
compression. Descendants of selected directories are counted once.
