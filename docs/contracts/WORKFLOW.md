<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus – UX-Workflow-Vertrag

Version: 0.6.1
Status: ENTWURF (background refresh, previous approved version 0.3.0)

The [network trust decision](../decisions/0001-network-trust.md) is accepted for the first release.

## 1. Zentrale Metapher

The forest contains one tree per configured Borg server. One server is
active for browsing at a time. Switching or closing a tree leaves all jobs
running. Use the last complete catalog generation of each repository to
show the latest occurrence of every path. Multiple jobs on independent
hosts may run at once. Each job retains its originating server, selected
versions and destination client independently of the current selection.

Mockup 05 remains the visual reference. The current three-column workflow
below takes precedence over historical dock and drag-and-drop proposals.

## 2. Workspace

| Area | Purpose |
|---|---|
| Toolbar | Client version, connection and host name. Hover, tap or focus the name for client telemetry. Open client settings via the gear. |
| Backup forest | Select a Borg server. |
| Workspace | Show the focused server, janusd version, CPU, throughput and its repositories. Highlight the focused repository without a checkmark. Show selection counts per repository. |
| Task Definition | Show the active repository's file tree, versions, filters and task options. |
| Tasks | Inspect, edit, copy or delete definitions and control individual restore runs. |

Empty columns collapse automatically. A populated column can also be
minimized and restored manually. The right column is empty until a
repository is focused. Clicking the focused repository again deselects
it and collapses the right column. Reopening restores the selection.
Client preferences open independently and leave the task intact.

## 3. Defining a task

### 3.1 Select files

For restore, expand folders on demand. A stack marker identifies paths with
multiple versions. Selecting a timestamp pins one occurrence and collapses
the history. Select at most one version per logical path. Report marked
objects, files, folders and decimal MB. Count overlapping folder selections
only once and account for explicitly selected older versions.

### 3.2 Search

Free text searches file metadata, including older occurrences. Field filters
cover name, path, type, inclusive size limits, modification and backup dates
and an archive dropdown. Clearing filters keeps selections and pins.

### 3.3 Combine repositories

One restore definition uses one server and one destination directory on
one client. Switching repositories changes the tree on the right. Keep
marks and expanded branches per repository, origin and generation.
Accumulate marks from all repositories of this server only. Check the
combined selection under **Details**. **Edit selection** returns
to the tree. A backup uses local source paths and one selected repository.

#### Client paths

Open **Browse** inline beside a path field. The client machine is named
above the picker. Open a directory by name and use the breadcrumb to go
back. Filter only the current directory. For backup, use checkboxes to
collect folders or files across pages and locations. Review or remove
individual paths in the selection list. For restore, choose any local directory
including the filesystem root. The availability of write access during
definition is advisory. An optional relative subfolder may include
several components. Opening the picker again resolves the existing
parent without creating directories. Check actual access at execution. Apply changes explicitly. Cancel
leaves the draft intact. Manual input remains available for planned paths.

Update **Backup size** in the editor and picker as the selection changes.
Count overlapping paths once. Use the selected server's published catalog
for the destination repository and authenticated client origin. Count only
unmatched paths locally. Show **Catalog estimate** if any size comes from
the catalog. The live files may differ. Recheck sizes on the client when
the backup starts.

### 3.4 Timing

Start immediately or choose a future local date and time. The first run
is independent of the repeat pattern. Keep repeat controls hidden until
the user checks **Repeat**. Offer four patterns for backups and restores.

- **Interval** sets elapsed minutes, hours, days or weeks.
- **Weekdays** selects one or more weekdays and a local time.
- **Monthly** selects one or more days in a grid and a local time every
  N months. Skip dates absent from a month.
- **Custom** edits one of five numeric cron fields at a time. Common
  minute intervals and weekday groups have shortcuts. Expand **Pick
  minutes** for individual minutes. Offer a synchronized text editor
  under **Cron expression**. Show the rule in readable form.

Keep the chosen settings when switching patterns. When **Repeat** is
off, omit all repetition data from the saved definition.

### 3.5 Save

Submit through the client service API. On opening or reconnecting, query
the same service for the task list and rebuild **Tasks** across servers.
A list refresh must never resubmit a task or reset its schedule.

Only a successful save adds the definition to **Tasks**. Expand a record
to inspect the paths and timing. Removal requires inline confirmation.
Place icon buttons at the top right of each task. **Edit** temporarily
removes the card from this list and opens the original in Task Definition.
Cancel restores the unchanged card. **Duplicate** keeps it visible and saves
under a new ID. Preserve the unsaved workspace selection in both cases.
Disable and enable keep the stored schedule. Use the revision to reject
stale changes. Do not edit or delete an active run.

For a new backup, **Start now** and **Schedule backup** save and activate
the task in one transaction. **Save definition** for a new restore and
**Save copy** for either task type leave the new task inactive. Use
**Start task** or **Schedule task** to activate it once enabled.

When editing an enabled backup or restore, **Save changes** applies the
selected start setting. **Now** runs the task immediately. **Date & time**
queues it for the selected instant. Apply the new **Repeat** settings in both cases. Warn
that restoring can replace existing files before the user saves the edit.
**Save changes** on a disabled task keeps it disabled.

Show progress, bytes, file count and a throughput chart on the task.
**Stop task** requests cancellation. Show the final result and average
speed after completion.

Show **Completed with warnings** for a confirmed backup with source
changes. For recurring tasks show **Last backup had warnings** next to
the next run time. Only the expanded task shows **Source changes**.
List affected paths, change type, available byte counts and any omitted
count. Flag copies that changed during the read as potentially inconsistent.
A clean run replaces the previous report.

The task runner inside client `janusd` requests pinned files from server
`janusd` and writes them locally.
Validate access, containment and collisions before writes. Never substitute
a newer version. After a recurring run finishes, show the task as waiting
with its next scheduled time. Reuse the same taskbar entry for the next
run. Never overlap runs of the same task.

### 3.6 Ladevorgänge und lange Aufgaben

- Jede potenziell lange Aktion – Host/Repo öffnen, Index-/Baumladen,
  Remote-DB-Abfrage, Backup erstellen, Restore, Check, Prune – zeigt stets die
  aktuelle Phase, was Janus gerade tut, aussagekräftige Zähler (erledigt/gesamt)
  und die verstrichene Zeit.
- Restzeit/ETA nur, wenn sie aus gemessener Arbeit glaubwürdig ableitbar ist;
  sonst unbestimmter Fortschritt und ehrlicher Status. Prozentwerte und ETAs
  werden nie erfunden.
- Das Feedback bleibt live, klar und ruhig (CleanMyMac-Anmutung) und vermittelt,
  dass Warten sinnvoll ist.
- Das Anlegen von Backups/Archiven wirkt beruhigend und motivierend durch
  Klarheit, eine Abschluss-Zusammenfassung und verständliche Ergebnisse – nicht
  durch Gamification oder unechte Erfolgsversprechen.
- Abschließbare Arbeit bietet Cancel. Ein Bestätigungsdialog erscheint nur, wenn
  der Abbruch Nebenwirkungen riskiert. Nach einer Cancel-Anfrage zeigt die UI
  `Abbruch angefordert`, bis Backend/Prozess tatsächlich gestoppt ist; danach
  `Abgebrochen`/`Gestoppt` oder die tatsächlichen Teileffekte.
- Bei Remote-DB-Laden stoppt Cancel die Anfrage/den Scan, wo unterstützt, und
  gibt Cursor/Ressourcen frei. Unvollständige Daten werden nie als vollständig
  präsentiert.

### 3.7 Background updates

A user opening Janus gets the last published tree immediately. A busy
indicator on the relevant server reports background activity. Keep browsing,
filtering, selection and history available. Avoid a global modal or a
blocking refresh on opening the UI. A first import with no prior generation has
an explicit initial-load state. A failure shows the age of the retained
snapshot and the retry state. Distinguish an offline client from a stale
catalog. Respect reduced motion and provide an accessible text equivalent.

Refresh page results coherently on publication. Retain selection and
filter context where possible. Never rebind an existing restore pin.
Show the destination machine and permitted root before executing a job.

## 4. Client settings and Hive invitations

Use the toolbar gear for appearance and workspace settings. For
[Janus Hive enrollment](../decisions/0002-janus-hive.md), open the gear
beside a server in **Servers**. Request the key from that saved server,
independent of workspace focus and unsaved edits. Hide the key when
closing or switching editors. Keep secrets out of UI preferences.

## 5. Responsive Verhalten

- Primärziel: Desktop-Browser (≥ 1280px).
- Tablet (≥ 768px): Sidebar einklappbar, Job-Dock als unteres Panel.
- Mobil: Nicht im Kernscope, aber Layout bricht nicht.

### 5.1 Pane-Größen und Layout-Persistenz

- Panes sind per Maus veränderbar (Trenner zwischen den Panels ziehen);
  Doppelklick auf einen Trenner setzt die Spalten auf Standardgrößen zurück.
- Das Web-UI wächst dynamisch vertikal mit seinen Inhalten (z. B. Task-Objekte
  unten); Scrollen bleibt auf die betroffenen Panels beschränkt.
- Layoutänderungen werden sofort gesichert (entprellt) – ohne explizites
  „Speichern“.
- Save settings and in-progress edits on the server. Switching servers
  during editing presents **Stay** and **Switch** inline. Escape cancels.
  A repository change on the same server requires no confirmation.
  Preserve the last acknowledged draft across reloads.

## 6. Design-Sprache

- Starke gestalterische Anlehnung an CleanMyMacs klare, hochwertige, ruhige
  Utility-Anmutung – ohne pixelgenaue Kopie.
- Konsistente Abstände, klare Hierarchie, leichte Oberflächen/Karten.
- Zurückhaltende Akzentfarbe und verständliche Icons.
- Farbschema: Neutrales Grau + ein Akzentton (vorläufig Blau/Teal, anpassbar).
- **Verbindliche Palette** („Janus Teal", aus Mockup 05; siehe auch
  `docs/mockups/janus-ui-mockup.html`):

  | Rolle | Hell | Dunkel |
  |---|---|---|
  | Seitenhintergrund `--page` | `#edf0ef` | `#151918` |
  | Flächen/Panels `--paper` | `#ffffff` | `#1d2321` |
  | Panelinnenfläche `--panel` | `#f7f9f8` | `#232a28` |
  | Trennlinien `--line` | `#e1e7e4` | `#2f3734` |
  | Text `--ink` | `#202927` | `#e3eae7` |
  | Sekundärtext `--muted` | `#6e7975` | `#9aa8a3` |
  | Tertiärtext `--soft` | `#909a96` | `#76827e` |
  | **Akzent** `--accent` | `#168b78` | `#3fb394` |
  | Akzentfläche `--accent-pale` | `#e7f4f0` | `#20312c` |
  | Akzentkontur `--accent-line` | `#9acbbd` | `#33544b` |
  | Gefahr/Abbruch `--danger` | `#b3564d` | `#d98177` |
  | Baumkonnektoren `--treeline` | `#c3ccc8` | `#3a4441` |

  Diese Werte sind die Referenz; Frontend und Mockups nutzen sie unverändert
  als CSS Custom Properties. Andere Themes dürfen als Alternative definiert
  werden, „Janus Teal" bleibt Standard.
- Icons: Lucide oder Phosphor (MIT-lizenziert).
- **App-Icon**: `assets/janus app icon.png` (verkleinerte Referenz:
  `docs/assets/janus-app-icon-256.png`) ist das verbindliche App-Icon und wird
  ab sofort in allen Janus-Oberflächen (Favicon, Toolbar-Marke, About/Info)
  verwendet.
- **Repo-Logo**: `assets/janus repo logo.png` (Referenz:
  `docs/assets/janus-repo-logo-400.png`) ist das verbindliche Logo für
  README und Dokumentation.
- Typografie: System-Font-Stack (`-apple-system, BlinkMacSystemFont, "Segoe UI", ...`).
- Der Benutzer muss keine UX-/Designvorgaben liefern.

### 6.1 Motion

Within **Task Definition**, slide the destination and time in from the
right. Slide the tree back from the left. Keep the tree mounted with its
filter, scroll position and selection intact. Move focus to the return
control or the forward control. Only the active page accepts input.
Use 240 ms, or switch immediately for reduced motion.

- Subtile, funktionale Transitionen für Panel-/Dock-Wechsel, Drag-and-drop-
  Feedback, Job-Zustände und Fortschritt.
- Kurz, konsistent, keine ablenkenden Effekte; nie als einzige Zustandsanzeige.
- `prefers-reduced-motion` wird respektiert: Animationen werden dann deaktiviert
  oder reduziert.
- Dauer: dezent, max. 300ms.
- Lade- und Fortschrittsanzeigen bleiben konsistent zur bestehenden Gestaltung
  (siehe 3.6); keine abweichenden Lade-Muster.

## 7. Design reference

Keep the original mockup intact. Review changes against the working client,
including navigation, keyboard access and selection retention.
