<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0003 · Device settings without a leader

**Accepted architecture.** A client can start without a server. A single
invitation provides the first contact. The client learns other servers
from its authenticated peers. No broadcast, network scan or leader is used.
The first contact serves preferences without any extra authority.

The connecting certificate must match the server's enrolled device and
source address. The database key for this deployment is the SHA-256
fingerprint of the authenticated client certificate. The browser never
provides an identity. Replacing a certificate currently requires a managed
identity migration. Certificate renewal remains separate work.

## Ownership

- Only a server opens SQL connections. Each server has its own administrative
  store, separate from its read-only catalog connection. No leader or shared
  Hive-wide database is required.
- A genuinely new device receives default preferences. A connection failure
  surfaces an error. Never publish default settings on connection failure.
- Replicate appearance and column widths between configured servers.
  Each server periodically pulls paged preference records. Merge by highest
  revision, breaking ties by issuer in byte order. This is eventual
  consistency. Concurrent writes replace whole preference records.
- Drafts and definitions belong to the selected Borg server and device.
  Changing repository on that server keeps the task. Server changes during
  editing require an inline decision. Flush the draft before switching.
- The single client TOML holds binding, local roots, identity and contacts.
  No SQLite database is required. Preferences and tasks stay server-side.
  A saved definition does not authorize execution.

## Recovery after client loss

The target design keeps client preferences and recurring task definitions
on the servers so that rebuilding a client needs no copy of its local
application state. The client still needs a configured contact and an
enrolled identity. On connection, recover preferences from the contact
and recurring tasks from their owning servers. No browser is required.
See [runner recovery](../contracts/TASKFRAMEWORK.md#23-recovery).

The current implementation can retrieve definitions again with the same
enrolled certificate. A replacement certificate has a different fingerprint.
The proposed replacement flow binds a new credential to the existing
logical client during enrollment and retires the previous binding. A
hostname or matching network address alone cannot establish continuity.
Automatic replacement and runner recovery remain future work.

## Provisioning

Create an isolated administrative database for each server. Run
[`state.sql`](../../janusd/sql/state.sql) as its owner with an existing
restricted login `janusd_state`. Permit that role to connect only to this
database from the server host. Supply connection parameters in the server TOML
and keep passwords in the encrypted system credential. The lab SQL links currently use
SCRAM over the private LAN without TLS.

Configure client identities under `[clients]` in the server TOML. For
replication, configure each authorized server in `[replicas]` with
`name = "IP:port"` and a corresponding pinned `name.pem` credential.
Configure both directions for mutual synchronization. Server certificates
for peer synchronization must allow both TLS roles. Use distinct device
and server credentials. The pull interval is 15 seconds.

From `janusd/`, follow the [Linux integration instructions](../../janusd/tests/linux/README.md)
and run `cargo test --release --locked --test linux -- --ignored hive:: admission:: discovery::`.
The loopback tests cover isolated profiles, replication, joining, replay
rejection and the automatic appearance of a new server on both running
clients. Each run uses disposable certificates and a private SQL socket.
