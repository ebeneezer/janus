<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus – Task-Framework-Vertrag

Version: 0.6.0
Status: ENTWURF (client and server execution, previous approved version 0.3.0)

The [network trust decision](../decisions/0001-network-trust.md) is accepted for the first release.

## 1. Prinzip

Jede Borg-Operation wird als **Task** modelliert. Ein Task ist eine eigenständige,
registrierbare Einheit mit definiertem Interface. Das Framework ist so gestaltet,
dass neue Tasks ohne Änderung am Kernsystem hinzugefügt werden können.

## 2. Definition and execution

A definition belongs to one client and one Borg server. A restore can
combine many repositories on that server into a single target directory.
Backups select local sources and a single destination repository.
Persist definitions and schedules on the selected server for this client.
A new restore or a copy of either task type needs a separate start or
schedule action. Show **Defined** for enabled tasks awaiting activation.
Creating a backup via **Start now** or **Schedule backup** activates it
within the same insert.

Saving an edit to an enabled backup or restore activates the revised
definition and replaces the previous schedule. **Save changes** uses
the selected start setting. **Now** requests an immediate run. **Date & time**
sets the first run to the selected instant. Both apply the revised repeat rule. Saving edits to a
disabled task leaves it disabled. Reject stale revisions and duplicate
activation. A stored definition alone never authorizes execution.

The optional first start is an instant in UTC milliseconds. A missing
start means immediate. Subsequent runs use either an elapsed interval in
minutes or a calendar rule with an IANA time zone. Omit both for a
one-off task. Older interval definitions remain valid.

Calendar rules use local time with ISO weekdays 1 through 7, local time
with dates 1 through 31 every N months, or a five-field numeric cron
pattern. Cron fields specify minute, hour, day of month, month and
weekday in that order. Allow lists, ranges, wildcards and steps over
ranges or wildcards. Both 0 and 7 represent Sunday in cron. If both
day fields are constrained, match either field. Never execute the
expression as code. Define clock-change and missed-run policies before
enabling execution.

### 2.1 Client service API

The UI passes the task type, server, sources, destination and schedule
to the client service API. The client validates this data and passes it
to the task runner inside the same `janusd` process. Only the client
service communicates with the server on behalf of the UI.

For a backup size preview, count each selected subtree once. Resolve
paths against the current published catalog on the selected server,
scoped to the destination repository and authenticated client origin.
Use existing metadata and count only unmatched paths on the client.
Flag the total as an estimate if it includes any catalog sizes. Never
use this estimate as the run total. The client checks live source sizes
when the backup starts.

Compare the live scan to the entries actually sent. A changed tree alone
must not cancel a backup. Include complete new or changed entries, identify
paths that disappeared before opening and flag unstable reads. Require a
nonempty stream, complete payloads, verified counts and digest, a clean end
and confirmation of the archive. A failed transfer must never become a
successful run with warnings. Store the observed totals and any source
changes with the run. Keep the exact count even when the detail list is
too large to store in full. Preserve the next scheduled time.

The UI can query the client's task list at any time. The list spans all
configured servers for this client, independent of the active repository.
Identify a task by its server and stable task ID. Report its state, the
current run's progress when running, and the next scheduled time when
waiting. Reloading the list has no scheduling or execution side effects.

Today the API stores definitions with `PUT /api/client/definitions/{id}`
and lists them with `GET /api/client/definitions?server=…`. The UI
combines these lists. Guard revisions on update, disable, enable and delete.
Only server `janusd` accesses the SQL backend. Store run transitions with
a conditional update of the current revision and prior run state.
The client accepts an explicit start through `POST /api/client/runs`,
reports per-task samples through `GET /api/client/runs` and handles
`POST /api/client/stop`.
A stored definition alone is no evidence of an active or waiting run.

If an upload ends without a valid trailer, keep Borg input open while
requesting rollback. Bound stalled writes and the wait for process exit.
Reap the importer before releasing admission and requesting a fresh index
pass. The enabled indexer defers checks during admitted uploads. After a
crash, let Borg verify local lock ownership through its standard locking
protocol. Preserve locks with live or uncertain owners. Never infer ownership
from a timer or delete lock files.

### 2.2 Runner lifetime and recurrence

The client task runner lives inside `janusd --client`. It starts a task
when due and tracks its run to completion. For a recurring task, after
completion it waits for the next scheduled time and starts again. A tick
during an active run cannot start a second copy. Independent tasks may
run concurrently. While waiting, the runner retains the task and its
next scheduled event inside the daemon. Each occurrence is a new run of
the same task. Closing the browser, reloading or switching repositories
has no effect on that registration. The next event is handled by the
daemon without a browser timer or a second submission from the UI.

### 2.3 Recovery

On startup or reconnection, client `janusd` retrieves the enrolled
client's recurring tasks and their schedules from each owning server.
Rebuild the in-memory schedule without an open UI or a local task database.
For a replacement machine this follows recovery of its logical client
identity. See [device recovery](../decisions/0003-client-state.md#recovery-after-client-loss).

Register each enabled recurring task once per owning server and task ID.
Repeated connections must not create duplicate timers. Use the saved
schedule and last run state to reconstruct the next event. A reconnect
alone never triggers a restore. Do not automatically run drafts, inactive
definitions or completed one-off tasks. Resolve an interrupted run before
retrying its writes. Retry unavailable servers independently.

### 2.4 Execution lifecycle

The runner schedules elapsed intervals from completion. Calendar rules
use the first occurrence of an ambiguous local time and skip missing wall
times. A due waiting task is claimed once after recovery. Interrupted
writes require review. Save the next event only after completion.

```mermaid
stateDiagram-v2
    [*] --> Entwurf: Select sources
    Entwurf --> Defined: Save definition
    Defined --> Waiting: Scheduled first run
    Defined --> Validiert: Immediate first run
    Waiting --> Validiert: Next start time reached
    Waiting --> AbbruchAngefordert: cancel()
    Validiert --> Warteschlange: OK (Job-Queue, FIFO/Priorität)
    Warteschlange --> Laeuft: Runner nimmt auf\n(execute() + progress-Callback)
    Laeuft --> Fertig
    Laeuft --> Fehlgeschlagen
    Entwurf --> AbbruchAngefordert: cancel()
    Validiert --> AbbruchAngefordert: cancel()
    Warteschlange --> AbbruchAngefordert: cancel()
    Laeuft --> AbbruchAngefordert: cancel()
    AbbruchAngefordert --> Abgebrochen: Arbeit tatsächlich beendet
    AbbruchAngefordert --> Fertig: Arbeit beendet vor Abbruch
    AbbruchAngefordert --> Fehlgeschlagen: Fehler vor Abbruch
    Fertig --> Waiting: Repeat enabled
    Fertig --> [*]: One-off task
    Fehlgeschlagen --> [*]
    Abgebrochen --> [*]
```

Zusätzlich: `cancel()` kann aus jedem aktiven Zustand aufgerufen werden. Der
Zwischenzustand `AbbruchAngefordert` bleibt aktiv, bis die Arbeit tatsächlich
beendet ist.

**Abbruch-Semantik:**

- `cancel()` ist eine **Abbruchanforderung**, kein sofortiger Zustandswechsel.
  `Abgebrochen` wird erst gesetzt, wenn die Arbeit tatsächlich beendet ist;
  solange der Abbruch läuft, bleibt der Task aktiv (UI: `Abbruch angefordert`).
- Der Runner leitet die Anforderung an das Backend weiter und bricht ab, wo
  unterstützt: DB-Backend-Abfragen per Query-Cancel (Cursor/Ressourcen werden
  freigegeben), Borg-Subprozesse über ein definiertes Cancel-Design (Signal,
  begrenzte Wartezeit, anschließendes Reap des Kindprozesses).
- Kritische Abschnitte ohne sicheren Stopp (Safe Stop Boundary) werden als nicht
  abbrechbar ausgewiesen; die Anforderung wird am nächsten sicheren Stopp-Punkt
  umgesetzt.
- Die Repo-Integrität bleibt gewahrt. Teileffekte/Teilergebnisse werden stets
  offengelegt und nie als vollständig präsentiert.
- Solange noch Arbeit ausgeführt wird, wird der Task nicht als `Abgebrochen`
  markiert.

## 3. Task-Registry

```rust
pub fn register(task: impl JanusTask + 'static) -> Result<(), RegistryError>;
pub fn find(name: &str) -> Option<Arc<dyn JanusTask>>;
pub fn for_each(f: impl FnMut(&Arc<dyn JanusTask>));
```

Die Registry wird beim Daemon-Start befüllt. Phase 1 registriert die Tasks
statisch; Phase 2 kann dynamisch ladbare Module unterstützen.

## 4. Task-Katalog

The internal catalog refresh runs independently of browser sessions.
Show progress per server. Allow independent backup and restore jobs on
different servers concurrently. Coordinate operations that compete for
the same repository using Borg locking. Keep prior catalog reads available
and distinguish waiting for a lock from a failed job. After external
changes or job completion, request reconciliation for the affected repository.


### Phase 1 (MVP)

| Task      | Eingabe                    | Borg-Kommando                | Beschreibung                        |
|-----------|----------------------------|------------------------------|-------------------------------------|
| restore   | Pinned path versions | Read via server `janusd` | Client `janusd` writes the files |
| check     | Repository                 | `borg check`                 | Prüft Repo-Integrität              |

### Phase 2

| Task      | Eingabe                    | Borg-Kommando                | Beschreibung                        |
|-----------|----------------------------|------------------------------|-------------------------------------|
| prune     | Repository + Regeln        | `borg prune`                 | Entfernt alte Archive nach Regeln   |
| compact   | Repository                 | `borg compact`               | Kompaktiert freigegebene Segmente   |
| mount     | Archiv oder Pfade          | `borg mount`                 | Mountet als FUSE-Dateisystem (r/o)  |
| create    | Pfade + Repository         | `borg create`                | Erstellt neues Archiv               |
| info      | Repository oder Archiv     | `borg info`                  | Zeigt detaillierte Informationen    |
| delete    | Archiv(e)                  | `borg delete`                | Löscht einzelne Archive             |
| rename    | Archiv                     | `borg rename`                | Benennt Archiv um                   |
| diff      | Zwei Archive               | `borg diff`                  | Zeigt Unterschiede zwischen Archiven|
| export-tar| Archiv + Pfade             | `borg export-tar`            | Exportiert als TAR-Archiv           |
| key       | Repository                 | `borg key change-passphrase` | Ändert Repository-Passphrase        |
| break-lock| Repository                 | `borg break-lock`            | Entfernt stale Locks nach SIGKILL  |

### Phase 3+

- `transfer` (Repo-Migration)
- `benchmark` (Borg-Benchmark)
- Custom-Tasks über Plugin-Interface

## 5. Restore execution and filesystem permissions

### 5.1 Client filesystem jobs

A job declares its execution host, enrolled client ID, local principal
mapping, approved root and exact requested operation. The client instance of `janusd`
independently verifies the authenticated job, target identity, freshness
and local access at execution time. Treat all paths as untrusted. Use
directory-relative operations, prevent traversal and symlink races, and
detect collisions under the destination filesystem's actual naming rules.

For backup, the client reads the authorized source tree. For restore,
the task runner inside the client process requests pinned files from
server `janusd`. The server reads from Borg and streams bytes and metadata
with bounded buffering. The browser receives progress and results only.

### 5.2 Restore writes

Only `janusd` in client mode writes restored data, through its internal
task runner. This rule covers local and remote restores. Never give a
Borg subprocess the target as its working directory or delegate writes
to an external extraction tool. The server never opens the target.

- The picker may select any client directory, including the root and
  proposed subdirectories. No data is written during planning.
- At execution validate the pinned versions and absolute destination.
  Resolve parent directories without following symlinks. Keep every
  write beneath the selected destination.
- Detect collisions across repositories and archives before writing.
  Reject overlapping selections. Serialize concurrent jobs that target
  overlapping paths. A new run replaces existing regular files after the
  stream has been verified. Reuse the same target on each occurrence.
  Publication is atomic per file. It does not form a directory transaction.
- Create archived symlinks as links. Never follow them during restoration.
- Apply ownership, ACLs and extended attributes as permitted. Report
  omissions and partial writes. Retrying must not silently duplicate a
  completed write. Report file and byte counts at the destination.

## 6. Drag-&-Drop-Kompatibilität

Jeder Task definiert, welche Objekttypen als Eingabe akzeptiert werden:

| Eingabetyp     | Beschreibung                                    |
|----------------|-------------------------------------------------|
| `PATHS`        | Eine oder mehrere Pfad-Versionen aus dem Wald   |
| `REPO`         | Ein Repository-Objekt                           |
| `ARCHIVE`      | Ein oder mehrere Archive                        |
| `ARCHIVE_PAIR` | Genau zwei Archive (für diff)                   |
| `PATHS_AND_REPO`| Pfade + Ziel-Repository (für create)           |

Das Frontend nutzt diese Information, um visuelles Feedback beim Drag zu geben
(grüner Rahmen = kompatibel, roter Rahmen = inkompatibel).

## 7. Fortschrittsmeldung

```rust
pub struct Progress {
	pub percent: Option<u8>,     // 0–100, None = unbestimmt
	pub bytes_done: u64,
	pub bytes_total: Option<u64>,
	pub files_done: u64,
	pub files_total: Option<u64>,
	pub current_file: Option<String>,
	pub message: String,
}

pub type ProgressSink = mpsc::Sender<Progress>;  // an WebSocket-Fanout
```

The client daemon can push progress to the UI over WebSocket. On
connection or reconnection, query the client service for the current task
list. A disconnected UI need not replay every missed progress event.

**Fortschrittsstufen und Indikatoren:**

- Fortschritt ist strukturiert: bekannte Gesamtmenge, erledigte Zähler
  (Dateien/Bytes/Items) und verstrichene Zeit. Eine ETA wird nur angegeben, wenn
  sie aus gemessener Arbeit ableitbar ist; bei unbekannter Gesamtmenge bleibt der
  Fortschritt unbestimmt (indeterminate).
- Auch wenn Borg schweigt, meldet der Task die aktuelle Phase und bearbeitete
  Arbeitselemente/Zähler. Granulare Borg-Fortschrittsdaten werden nicht erfunden,
  wenn sie nicht verfügbar sind.

## 8. Trust and execution

Use the enrolled device's existing Janus network session for all tasks.
Switching server, choosing files, scheduling a backup or restoring from
multiple archives requires no additional login or per-item approval.
Enforce the execution host's local OS permissions without interactive
privilege escalation. Return actionable errors for denied operations.
Reject jobs from outside the network and jobs sent to the wrong client.
See ARCHITECTURE §11.

Changes require review and approval before implementation.
