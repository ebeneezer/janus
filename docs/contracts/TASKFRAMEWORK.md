<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus – Task-Framework-Vertrag

Version: 0.5.0
Status: ENTWURF (client and server execution, previous approved version 0.3.0)

The [network trust decision](../decisions/0001-network-trust.md) is accepted for the first release.

## 1. Prinzip

Jede Borg-Operation wird als **Task** modelliert. Ein Task ist eine eigenständige,
registrierbare Einheit mit definiertem Interface. Das Framework ist so gestaltet,
dass neue Tasks ohne Änderung am Kernsystem hinzugefügt werden können.

## 2. Definition and future execution

A definition belongs to one client and one Borg server. A restore can
combine many repositories on that server into a single target directory.
Backups select local sources and a single destination repository.
Persist definitions and schedules on the selected server for this client. Show **Defined** in
the bottom taskbar. Execution and scheduling are deferred. A saved
definition alone must never initiate filesystem or archive access.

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

The following execution lifecycle applies when a runner is available.

```mermaid
stateDiagram-v2
    [*] --> Entwurf: Select sources
    Entwurf --> Defined: Save definition
    Defined --> Validiert: Validate at dispatch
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
    Fertig --> [*]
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
| restore   | Liste von Pfad-Versionen   | `borg extract`               | Stellt Dateien wieder her           |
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

For backup, the client reads the authorized source tree. For restore, only
the selected target's local executor may write final files. Keep the bytes
out of the browser. Apply ownership, ACLs and extended attributes only as
permitted. Report any omissions, partial writes, cancellation or loss of
connectivity. A retry must not silently repeat a completed write. Reject
arbitrary shell commands and unrestricted path access.

### 5.2 Local extraction

The following working-directory rule applies when the extracting Borg
process runs on the destination host. For a remote client, a server-side
working directory never designates a client path. The client enforces
equivalent containment, collision and per-item checks on delivery.

- `borg extract` schreibt in das aktuelle Arbeitsverzeichnis des
  Subprozesses und hat keinen Zielparameter. Der Task-Runner setzt daher
  das **validierte Job-Zielverzeichnis** als CWD des Borg-Subprozesses –
  die Zielentscheidung fällt im validierten Job-Objekt, niemals in einer
  ungeprüften UI-Pfadauswahl.
- **Zielvalidierung**: absoluter, kanonischer Zielpfad; existierende
  Symlinks werden bei der Validierung nicht verfolgt (O_NOFOLLOW-
  Semantik). Der Restore bleibt auf dieses Ziel beschränkt.
- **Kollisionen**: Items, die denselben Zielpfad erzeugen würden (auch
  über verschiedene Repos/Archive hinweg), werden vor Ausführung erkannt.
  Standard: Abbruch mit Klartext-Befund; `overwrite`/`skip` sind
  explizite, protokollierte Ausnahmen – kein stillschweigendes
  Überschreiben.
- **Symlinks**: extrahierte Symlinks werden als Symlinks erzeugt (kein
  Follow beim Schreiben); ein im Ziel bereits existierender Symlink, der
  aus dem Ziel hinausführt, bricht den Job ab.
- Validate pinned versions, path containment and destination collisions
  automatically. Network membership already covers every repository.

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

Der Daemon sendet Fortschritt über WebSocket an verbundene Clients.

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
