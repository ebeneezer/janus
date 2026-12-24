<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Restore runner

Use the same release on both nodes. The client provides task control and
writes the destination. The server resolves entries in its SQL catalog.
No database connection or Borg credential is required on the client.

## Server

Configure the existing mutually authenticated listener, Borg series 1,
absolute repository paths and the catalog read role. Install Borg 1.4
with its Python bindings available to the system Python. Use the encrypted
systemd credential borg-pass for the repository passphrase. Use private
temporary storage. The server shares its storage with the backup writer.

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

Restore regular files, directories and symbolic links, up to 250,000
resolved entries per request. Link targets retain the exact original byte
sequence and link modification time. Restored links can point outside the
tree. Special files and hard-link references remain unsupported. Regular
file modification times have second resolution. Original modes,
ownership, ACLs and extended attributes are not restored. The export can
spend considerable time reading archive metadata before emitting bytes.
The UI reports rates over the elapsed run, including preparation.
See [Backup](backup.md) for archive creation on registered repositories.

## Verification

From `janusd`, run `cargo test --locked` and build the release. With the
PostgreSQL tools, OpenSSL and Borg 1.4 in PATH, run
`python3 -B tests/linux/runner.py /path/to/janusd /path/to/web` as a
non-root user. The web directory must contain both the built page and
the application icon. The test creates a private SQL cluster, TLS
identities and an isolated Borg archive. It checks parallel restores,
replacement, duplicate starts, cancellation and recurrence.
