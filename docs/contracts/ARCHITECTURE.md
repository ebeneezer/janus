<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus architecture

Version: 0.11.2
Status: ENTWURF (draft for review, supersedes draft 0.11.1)

## Correctness at the source

The maintainer prohibits compensating watchdogs, obsolete compatibility
paths and one-off bypasses. The owner of each operation must implement the
general rule and expose its outcome. Callers consume this outcome and never
infer success from elapsed time. Apply the [code contract](CODESTYLE.md#fix-defects-at-their-source)
to the client, server, database adapters, UI, build and updater.

The [network trust decision](../decisions/0001-network-trust.md) is accepted for the first release.

## 1. Scope

Janus explores and restores Borg archives. The deployed system includes a
browser, an SQL catalog and instances of one Rust program, `janusd`.
Run a server instance on each managed Borg host and a client instance
on each participating workstation or other backup/restore endpoint.
Develop and test on Linux on Janus-Dev. Preserve portability.
Keep OS service management, filesystem APIs, identities and credential
stores behind platform boundaries.
The existing HTML mockup and Svelte design remain the UI baseline.

## 2. Components

```mermaid
flowchart LR
    Browser["Svelte 5"] -->|submit task or request list| Client["janusd --client · service API"]
    Client -->|task list and progress| Browser
    Server --> Config["Server-owned settings, drafts and definitions"]
    Client -->|validated task| Runner["Task runner inside client janusd"]
    Runner -->|run state and next start| Client
    Runner -->|restore writes| FS["Client filesystem"]
    Runner -->|request pinned files| Server
    Server -->|stream data and metadata| Runner
    Client <-->|queries, jobs and status| Server["janusd · Borg host"]
    Server --> Borg["Local Borg operations"]
    Server --> Store["Typed SQL adapter"]
    Index["Local indexer"] --> Store
    Index -->|binary metadata| Repos["Borg repositories"]
    Borg --> Repos
    Store --> SQL["Shared SQL catalog"]
```

The diagram describes the target design. The client serves the static
web build and retrieves settings from its configured contact server. The server probes Borg and
reads the published PostgreSQL catalog through its adapter. Both profiles
report telemetry. Client connections use provisioned TLS identities.
The client runs restore tasks. The optional [server indexer](../../packaging/systemd/indexer.md)
reads Borg 1.4 and writes through the PostgreSQL adapter. No HTTP endpoint accepts index data.
See [signed Linux updates](../../packaging/update/README.md) for delivery
of the shared executable, web build and UI sources.

One forest may span many hosts. A
configured server is one tree and owns one or more repositories. Several
servers may share a host. The active UI selection never limits the set of
servers being indexed or running jobs. Scope routes, pagination, events,
cache keys and tasks by stable identity. Do not infer identity from a label,
a DNS name or the active browser tab.

### 2.1 One executable, two service profiles

Use one Cargo binary target and one process name, `janusd`. Default to the
server role. Only `--client` activates the client role and the web UI. Build for each
target platform from the same source. A profile controls initialization
and registration of services, including listeners and background tasks.

| Service | Server | Client |
|---|---|---|
| Configuration, identity, job messages, logging, cancellation | Yes | Yes |
| Browser UI and client settings | No | Yes |
| Process telemetry | Yes | Yes |
| Persist preferences, drafts and definitions | Yes | No |
| Local Borg repository reader, indexer and SQL catalog | Yes | No |
| Local file selection, backup source and restore destination | No | Yes |
| Read pinned Borg items and serve restore streams | Yes | No |
| Start and repeat restores, write restored files | No | Yes |
| Enforce client permissions and report local progress | No | Yes |

Reject an unknown profile before opening resources. Do not infer a role
from installed software or accept role changes in remote job messages.
Only initialize credentials required for the active profile. If one host
serves both purposes, the proposed deployment runs two instances of the
same executable with separate OS identities and configuration. Keep this
option independent of the browser session.

### 2.2 Filesystem authority

The UI submits the task definition and queries the task list through
the service API of the local client. Its `janusd` process hosts both that
API and the task runner. The runner retains recurring tasks between runs,
even with no UI connected. The selected server persists the definitions.
See TASKFRAMEWORK §2 for the distinction between a task and its runs.

At the scheduled time the client task runner
starts the task, requests the selected generations from server `janusd`
and writes the returned files and metadata into the selected directory.
The server resolves the pins and streams the data from Borg. The same
contract applies if the two profiles run on the same machine.

Only the client process writes at the restore destination. This includes
creating temporary files, directories and links, committing final names
and restoring attributes. The browser, server and Borg subprocesses have
no destination write role. Each run uses the enrolled client identity and
the local permissions of its daemon. Check the destination, containment
and collisions again during execution. The development client's elevated
read access enables browsing. The future writer needs appropriate local
write permissions. See TASKFRAMEWORK §5.

An online client can browse the published catalog even when a separate
restore destination is offline. Never redirect a disconnected client's job to the web
server's own filesystem. The client needs no SQL credentials. Commands are
typed operations with a job ID, expiry and replay protection. Require mutually
authenticated, encrypted communication. File bytes travel outside the browser
and catalog. The wire protocol and transfer mechanism remain open. The diagram specifies responsibilities, not a socket direction.

## 3. Backend and synchronization

Use Rust 2024, Cargo, Axum and Tokio. Keep blocking storage work and bounded
binary decoding off the HTTP executor. Separate HTTP and task budgets from
import workers. Expose progress, counters, errors and cancellation by WebSocket.
Only report a percentage or ETA when measurable.

Collect telemetry in both profiles. Time Borg reads and SQL imports
separately. Stream restore data with bounded buffers and backpressure.
Measure client receipt and destination writes independently, including
items, bytes, elapsed time and failures. Report end-to-end throughput
at the destination. Overlapping stage durations are not additive.

- **Indexer**. Start automatically at daemon startup, periodically and after
  local mutations. Account for independent writers such as scheduled backups.
  Coalesce concurrent notifications per repository. A change during indexing
  requests a follow-up pass. Bound parallelism across repositories and hosts.
  See DATAMODEL §3 for correctness and timing.
- **Client task runner**. Start each restore once at its scheduled time.
  For a recurring task, wait until the current run has finished, then wait
  for the next scheduled occurrence. Separate tasks can run concurrently.
- **Server Borg operations**. Dispatch operational commands via version-specific Borg
  subprocesses. Cancel cooperatively, then signal the child process group,
  allow a grace period, escalate if required and reap. Drain both pipes
  concurrently with bounded buffers. Report forced termination and possible
  stale locks. At the next inventory, use normal Borg locking to reclaim
  abandoned local locks. Forced lock removal remains a separate explicit
  maintenance task.
- **HTTP**. Serve the browser, paged queries and job control. JSON is
  appropriate for bounded API messages. Full archive listings must have a
  binary path to the indexer. Never build an in-memory JSON tree of an archive.

## 4. Server and repository access

Configure the Borg series once per server. Repositories refer to their
server. Map the configured series to trusted executables and binary readers.
Verify actual compatibility before opening the repository. A selection change
does not convert data. Reject mismatches and unsupported readers explicitly.

| Series | Repository inventory via CLI | Diagnostic file listing |
|---|---|---|
| 1.4.x | `borg list --json REPO` | `borg list --json-lines REPO::NAME` |
| 2.x | `borg -r REPO repo-list --json` | `borg -r REPO list --json-lines aid:ID` |

The tested 2.x baseline is 2.0.0b25. Later releases require compatibility
tests. In 1.4 the repository is positional or supplied by BORG_REPO.
Text output can corrupt non-UTF-8 paths. Preserve the original bytes
through the binary reader. See DATAMODEL §1.3. A diagnostic listing is
insufficient to infer byte-exact restore paths.

Use local access on each Borg host for the fast path. SSH and supported
remote transports are explicit alternatives for operational tasks.
Resolve secret references locally via credential providers. Keep secrets
out of arguments, responses, logs, task events and catalog records.

## 5. Persistence

The catalog API is a Rust interface in the process. Each server-side
indexer connects directly to SQL via its adapter. No import web service,
network callback or open inbound indexer port is required. Borg changes
can be discovered locally without exposing an external trigger.

In server mode, `janusd` reads local TOML configuration and must never
open a companion SQLite database. Only servers use the catalog backend.
Clients keep a server binding and provisioned device credentials. They obtain the
repository inventory and catalog pages from the server process.
Expose the normalized catalog via a separate typed Rust `CatalogStore`
interface. Keep SQL, transactions, indexes and bulk protocols inside
adapters. PostgreSQL is the reference target. Permit other SQL adapters. No document store is required.
Borg owns backup contents and deduplication. SQL stores metadata and
relationships, including every occurrence in an archive. Never mirror the
catalog as a second set of JSON objects in the configuration store.

## 6. Runtime host cache

Cache bounded pages under server, repository, published generation and
query. Hold a lease while in use. On close, evict after a grace period
once all UI and job leases are released. Enforce an RSS budget. Reload
evicted pages from SQL. Pin restore references durably. Discard or
revalidate stale cursors after publication. Never preload an entire tree.

## 7. Frontend (SPA)

- **Stack (verbindlich)**: Svelte 5 + Vite + TypeScript. Entscheidung des
  Auftraggebers gegen React/Vue/Vanilla begründet: komponentenfeingranulare
  Reaktivität ohne VDOM (Live-Task-Ticker, große lazy Trees), eingebaute
  Transition-Engine für die CleanMyMac-Anmutung (`prefers-reduced-motion`
  ist Idiom, nicht Nachbau), kleine Runtime, minimaler Dependency-Churn.
- **JS-Quarantäne (verbindlich)**: JavaScript existiert ausschließlich als
  Build-Artifact. Handgeschriebene `.js`-Dateien sind im Frontend-Quellbaum
  verboten und per Linter/CI zu erzwingen; geschrieben wird nur `.svelte`
  und `.ts` (TypeScript `strict`, `any` verboten). Der Daemon, alle
  Build-Skripte für Artefakte und jede Logik außerhalb des Browsers bleiben
  reines Rust im Daemon. WASM/C-Routen für das Frontend sind geprüft und
  bewusst verworfen: kein direkter
  DOM-Zugriff ohne JS-Klebstoff, kein reifes Komponenten-/DnD-Ökosystem,
  geschätzter Mehrfachaufwand für das interaktionsgetriebene UI.
- Kein UI-Kit (MUI/Chakra/Bootstrap): das individuelle Objekt-Design wird
  als eigene Primitives gebaut – CSS-Custom-Properties mit der verbindlichen
  Palette aus WORKFLOW §6.
- Drag & Drop: native HTML5-DnD-API mit eigenen MIME-Typen
  (`application/janus-host`, `application/janus-object`,
  `application/janus-task`) für den Objektfluss zwischen Panes;
  `svelte-dnd-action` (MIT) nur falls Listen-Sortierung gebraucht wird.
- Virtualisierter Baumexplorer (Lazy-Load bei > 1000 Einträgen pro Verzeichnis).
- Design-Sprache: CleanMyMac-inspiriert – helles, aufgeräumtes UI, Objekt-Metapher
  (abgerundete Rechtecke), sanfte Animationen max. 300 ms.
- WebSocket für Echtzeit-Fortschritt laufender Tasks.
- UI-Sprache und Farbtheme sind einstellbar: Themes als CSS-Custom-Properties
  (Laufzeitumschaltung ohne Neustart), Übersetzungen als statische Bundles;
  im Konfig-Speicher liegen nur die gewählten Werte.
- Frontend-Build (`vite build`) erzeugt statische Assets, die janusd direkt
  ausliefert – kein separater Node-Server im Betrieb.

## 8. systemd-Integration

- The Debian development unit `janusd.service` runs `janusd --client` with Type=exec and Restart=on-failure.
- Scheduling belongs to janusd. Optional OS timers may request an earlier check.
- Socket-Activation möglich (Phase 2).

## 9. Erweiterbarkeit: Task-Framework

Jeder Task ist ein eigenständiger Handler mit definiertem Interface
(skizziert; verbindliche Ausgestaltung im Task-Framework-Vertrag):

```rust
pub trait JanusTask: Send + Sync {
	fn name(&self) -> &'static str;
	fn input_type(&self) -> TaskInput;          // Paths, Repo, Archive, ...
	fn validate(&self, ctx: &TaskCtx) -> Result<(), TaskError>;
	async fn execute(&self, ctx: TaskCtx, progress: ProgressSink) -> Result<(), TaskError>;
	async fn cancel(&self, ctx: &TaskCtx) -> Result<(), TaskError>;
}
```

Registrierung tabellarisch (`registry: &[TaskSpec]`), kein `if/else`-Dispatch.

Phase 1: `restore`, `check`.
Phase 2: `prune`, `compact`, `mount-readonly`, `create` (neuer Snapshot).
Weitere Tasks werden über dasselbe Interface registriert.

## 10. Configuration ownership

Each host uses one protected settings file, `/etc/janusd.toml`.
On the server it defines Borg repositories, identities, maintenance,
database endpoints and listener settings. Only servers access SQL.
On the client it holds local bootstrap settings, its device identity and
the verified server list. Start with no servers and join by invitation.
The client obtains other servers automatically over authenticated connections.
See [device state](../decisions/0003-client-state.md).

## 11. One trust boundary per Janus network

See the [Janus Hive enrollment decision](../decisions/0002-janus-hive.md).

Enroll a machine once. Every member can perform every Janus operation
throughout that network, including configuration and maintenance.
Nonmembers have no access. There are no per-server logins, per-item
permission prompts, user role matrices or repository grants. Service profiles
determine which software runs on a machine. They do not partition the forest.

The web session uses the enrolled client's identity. A browser on the same
LAN is not automatically a member. Establish membership and encrypted
channels in the background, without disclosing credentials to page scripts.
Reuse the session across servers, jobs and reconnects. Unknown, foreign or
revoked devices cannot use the network. Invalidate active sessions on
revocation. Do not let a failed handshake fall back to anonymous access.

A compromised member can use the entire forest. For independent trust
domains, deploy separate networks, each with its own enrollment authority,
catalog, credentials and job routing. Never merge their trees or grant
cross-network access by matching labels or host names. Membership grants
Janus operations. OS permissions, restore containment, collision handling
and protection against misdirected jobs still apply automatically.

Only client instances serve browser assets. The local indexer
initiates its SQL connection. No import endpoint is exposed. Use a dedicated
administrative store per server. Use one database login per server for all connections.
The login owns the server's databases and objects. Keep backend administration
credentials separate. Clients need no database credentials. Verify the SQL server's
identity and use encrypted transport. Keep secrets, file content and raw paths
out of logs. Use typed jobs and bounded input. Never expose arbitrary shell,
SQL or filesystem passthrough.

The development service uses pinned certificates between daemons. It permits UI
changes without a separate browser login. Use loopback or an isolated development network of trusted test devices. Test one enrollment across two servers, unattended
reconnect, automatic rejection of nonmembers, live revocation and isolation
between two networks with identical server names.

Changes require review and approval before implementation.
