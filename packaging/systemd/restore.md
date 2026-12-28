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
temporary storage. Catalog indexing supports Borg 1.4 and 2.0.0b25.
The server shares its storage with the backup writer.

Borg takes native locks on the repository. SQL selects exact occurrences.
Borg 1.4 resolves the selected archive IDs once per repository and verifies
the transaction around export. Borg 2 selects by archive ID. An unavailable archive, mismatched path or
incomplete stream must fail the restore before publication.

## Client

Allow writes at the intended targets under the service account. Paths
shown in the picker need not be writable. Reserve free space for the new
files alongside the current ones. The service stages files in a private
directory on the destination filesystem and uses rename for each file.
A failed publication can leave a partial tree. Staged files are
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

Restore resolves up to 250,000 entries per request. The client applies
permitted numeric ownership, ordinary modes, modification times and
supported user.* attributes when present in the stream. Existing directories
keep their metadata. Special permission bits, ACLs and unsupported attributes
are excluded. A restore cannot recover metadata missing from an archive.
Symlink targets may point outside the tree. Regular hard links require a
safe preceding target. Named pipes are staged privately. Device creation
requires an existing privilege and a nodev destination. Devices are never
activated or replaced. Review reported omissions and metadata warnings.
The UI reports rates over the elapsed run, including preparation.
See [Backup](backup.md) for archive creation on registered repositories.

## Verification

From `janusd/`, follow the [Linux integration instructions](../../janusd/tests/linux/README.md)
and run `cargo test --release --locked --test linux -- --ignored runner:: backup::`.
This uses dedicated test databases on the central SQL host, TLS identities and isolated Borg archives.
It checks parallel restores, replacement, duplicate starts, cancellation,
recurrence and exact symbolic link targets and timestamps.
