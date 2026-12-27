<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Restore runner

Use the same release on both nodes. The client provides task control and
writes the destination. The server resolves entries in its SQL catalog.
No database connection or Borg credential is required on the client.

## Server

Configure the existing mutually authenticated listener,
absolute repository paths and the catalog read role. Install the matching
Borg CLI on the server. Use the encrypted
systemd credential borg-pass for the repository passphrase. Use private
temporary storage. Catalog indexing requires detected Borg 1.4.
The server shares its storage with the backup writer.

The reader checks for an exclusive Borg lock before and after the export.
It cannot take a repository lock on a read-only mount. Avoid concurrent
repository maintenance. An unavailable archive, mismatched path or
incomplete stream must fail the restore before publication.

## Client

Allow writes at the intended targets under the service account. Paths
shown in the picker need not be writable. Reserve free space for the new
files alongside the current ones. The service stages files in a private
directory on the destination filesystem and uses rename for each file.
A failed publication can leave a partial tree. New regular files are
private to the service account. A final file or symbolic link can be
atomically replaced. The writer never follows a link in any parent,
including the selected root. Staging uses flat private names.

Save a definition and use the play icon to start it or arm its start time.
The browser may be closed. Up to eight jobs run concurrently. Overlapping
target selections wait for the other writer. Stop requests are cooperative.
The stream is checked before publication. Once publication starts it
continues through its critical section. After a daemon restart inspect
any interrupted run before manually restarting it.

## Current limits

Restore regular files, directories, named pipes and symbolic links, up to 250,000
resolved entries per request. Link targets retain the exact original byte
sequence and link modification time. Restored links can point outside the
tree. Named pipes are staged with owner-only access. Device nodes remain
in the archive. The restore reports these omissions and leaves existing
devices untouched. Hard-link references remain unsupported. Regular
file modification times have second resolution. Original modes,
ownership, ACLs and extended attributes are not restored. The export can
spend considerable time reading archive metadata before emitting bytes.
The UI reports rates over the elapsed run, including preparation.
See [Backup](backup.md) for archive creation on registered repositories.

## Verification

From `janusd/`, follow the [Linux integration instructions](../../janusd/tests/linux/README.md)
and run `cargo test --release --locked --test linux -- --ignored runner:: backup::`.
This uses dedicated test databases on the central SQL host, TLS identities and isolated Borg archives.
It checks parallel restores, replacement, duplicate starts, cancellation,
recurrence and exact symbolic link targets and timestamps.
