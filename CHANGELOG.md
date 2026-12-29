# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### 0.1.88 · Live backup compression

- The task ribbon and expanded view show the cumulative savings during a compressed Linux backup. A value of 1.00 means no savings and 1.10 means 10% less payload. Uncompressed blocks count at their original size.
- Android ARM64 build 34 tracks this release.

### 0.1.87 · Backup stream compression

- Each Linux source client selects Off, LZ4 or Zstandard level 1 under Client settings → Backup. Zstandard is the default. The selection takes effect on the next backup.
- The JNB4 upload protocol compresses bounded blocks before TLS. The server verifies the original stream before completing the Borg import. Repository compression and restore formats are unchanged.
- Update both ends before the next backup. Android ARM64 build 33 remains a management client without a local backup runner.

### 0.1.86 · Interactive Linux installation

- One signed, self-contained x86-64 installer selects the Debian or Alpine package and sets up a client or a server. Clients list the selected interfaces with DNS-checked browser URLs or IP addresses.
- Existing installations require explicit confirmation before reinitialization. Previous state, keys and service definitions are retained offline. Use automatic updates to preserve the current identity.
- Android ARM64 build 32 tracks this release.

### 0.1.85 · Compact task summaries

- Completed tasks group repository, volume and file count on the left and align transfer rates on the right. Numbers stay with their units. Narrow cards stack the metrics.
- Repeating tasks show the previous warning beside the title and keep the next scheduled time separate from progress and ETA. Completed tasks retain their yellow warning status.
- Android ARM64 build 31 uses the same summary and retains the mobile action layout.

### 0.1.84 · Internal update scheduling and lower memory use

- Linux clients and servers check GitHub from the running daemon. The initial check follows startup by 30 seconds. The default interval is 300 seconds. The installer remains isolated and verifies the signed package before activation. In-process backup, restore and repository maintenance work postpones automatic activation.
- Client settings → Software updates accepts whole seconds from 30 to 86400. The interval stays on this device and changes without a restart. Android ARM64 build 30 retains immediate foreground checks and manual checking.
- Existing Linux hosts require a one-time service transition after installing this release. Follow [signed update deployment](https://github.com/ebeneezer/janus/blob/v0.1.84/packaging/update/README.md) to replace the systemd timer or the Janus cron entry. Keep the existing service account, key and configuration.
- When pruning and compaction are due together, pruning runs first. Their intervals remain independent.
- Backup scans store sorted directory names together and release blocks of path and metadata records as the transfer advances. Directory validation and change detection remain in place.
- Restore planning checks destination paths without duplicating them. Export tracks hard-link targets in the selection table. Catalog and task pages reuse decoded JSON values.

### 0.1.83 · Live task details

- Backup and restore captions stay still until they first overflow. They then scroll continuously until the run ends, including when the caption shrinks or the panel grows. Each new run starts with a fresh measurement.
- Repeated text fills the available width without a visible reset. Hover, keyboard focus and reduced motion remain supported. Android ARM64 build 29.
- Expanded tasks show the actual transfer samples and run-wide minimum and maximum rates. During backups and restores, four scrolling lines show recent file names sampled up to four times per second. Names stay in client memory.
- Warning text is highlighted in yellow without recoloring the next scheduled time, progress or ETA.

### 0.1.82 · Stable task ribbons

- Live backup and restore rates keep two decimal places on the task ribbon. When the file count or rate changes width, scrolling preserves its position in pixels. Text that fits stays still. Hover, keyboard focus and reduced motion retain their existing behavior.
- This release does not change the backup protocol or network settings. Android ARM64 build 28 uses the existing signing identity.

### 0.1.81 · Borg operations and SQL catalog

- Browse, search, history and restore selection use the published SQL catalog. The indexer coalesces updates by repository, skips unchanged timer checks and reads new item blocks once. UI refreshes follow catalog publication.
- Borg owns repository deletion and locking on the original paths. Compaction no longer walks the entire repository twice to estimate freed space. New Borg 2 backups use stable names per peer and task. Existing series keep their previous grouping.
- JNB3 negotiates capabilities before backup. Unchanged directory listings and regular file hard links reuse earlier work. Supported user attributes are forwarded to Borg 2. Restore selects exact paths from SQL and preserves permitted local metadata. The job reports limitations including unsupported attributes and hard-link handling.
- Update server and client together before starting new transfers. The service account must be able to take a Borg repository lock. Existing catalogs and archives are retained. Android ARM64 build 27 keeps its signing identity.

### 0.1.80 · Borg special file handling

- Janus archives named pipes and device metadata, including major and minor numbers. Unix sockets are ignored. Only ordinary file contents count toward the byte total.
- Restore recreates named pipes privately. It leaves device nodes untouched, restores the other entries and reports skipped devices with a count and bounded path details. No additional privileges are required.
- Update the server and client before backing up these entries. Existing archives remain readable. Borg runs on the server. Android ARM64 build 26 keeps its signing identity.

### 0.1.79 · Backup size for folders with special files

- Selecting a directory now counts regular file bytes without opening file contents, devices, sockets or pipes. The size preview flags unsupported entries that would block a backup. Archive rules and source permissions are unchanged.
- Android ARM64 build 25 retains its application ID and signing identity.

### 0.1.78 · Join a Hive from a QR image

- On a new Linux client, select or paste an invitation QR image. Janus reads it immediately and pairs the browser after a successful join. No console command or waiting for local approval.
- Restrict access to the web port before first use. Anyone who can reach an unclaimed client can enroll it in a Hive using a valid invitation. The web interface uses HTTP. Use a trusted private network or a protected tunnel.
- Existing members retain browser approval. Interrupted first joins can retry. Android ARM64 build 24 retains its application ID and signing identity.

### 0.1.77 · Direct QR enrollment for new Linux clients

- An unenrolled client opens Join a Hive directly. Without a private setup link, authorize the browser once on the client using the displayed command as the Janus service user. The QR image stays in the browser until authorization. No existing Hive browser is required.
- Enrolled clients retain browser approval and recovery. Use HTTP only on trusted private networks.
- Android build 23 and Linux now build the web interface from the active workspace when reusing compiler caches.

### 0.1.76 · HTTP browser access

- The Linux web interface temporarily uses HTTP on the existing port. Use a trusted private network only. Browser sessions and data travel in cleartext. Reauthorize the browser after updating. Hive transport and update downloads remain encrypted.
- Android build 22 retains the separate app identity introduced in build 20.

### 0.1.75 · Separate Android installation and HTTPS names

- Android build 21 uses `io.github.ebeneezer.janus`. If you have build 19 or earlier, keep the old app and its Hive entry. Install the signed APK separately, open it from the installer and join with a fresh invitation. The two apps have separate data and update channels. The original app does not receive this release.
- Linux clients can detect existing site certificates, including wildcards. The requested name must be covered by the certificate and resolve on the client to the receiving address. The browser still needs to trust the issuer. Automatic mode requires consent before publishing a new Tailscale name.
- See the [manual](manual/manual.pdf), pages 14 and 28, for Android enrollment and updates.

### 0.1.74 · Confirm QR server admission

- Linux and Android (build 19) close the QR dialog when the Hive confirms admission. A persistent notice names the server, distinguishes discovery from completion and keeps the new server visible even with an active search. Your selected server stays selected.
- If the Linux browser loses the response during admission, it checks that import's result through the authorized client session. It never uploads the QR again automatically. The client keeps up to 64 results in memory for two minutes. It stores no images or invitations in these receipts.
- See the [illustrated procedure](manual/manual.pdf), page 16.

### 0.1.73 · Add a server by QR

- On an enrolled Android or Linux client, open **Client settings → Add server by QR** to scan or import the first QR of a server without peers. Android build 18 reuses the same photo picker for initial enrollment and server pairing. Desktop browsers also accept pasted images. Janus verifies both servers and shares the new server with enrolled clients, including Android. Existing browser sessions, jobs and repositories stay in place. See the [illustrated procedure](manual/manual.pdf), page 16.
- A client invitation cannot link two Hives. Use a verified first QR only. Control access to the new server until the first admission completes.

### 0.1.72 · Join a Hive from a Linux browser

- An authorized browser on a new Linux client can scan an invitation, select a PNG, JPEG or WebP image, or paste a screenshot. The client accepts the first server QR and invitations issued through an enrolled device. A single valid scan starts admission immediately.
- The installer can pass a QR image through the existing private input pipe. This also works before a client has a trusted web certificate. Existing memberships and the approval process for additional browsers are unchanged.
- Android build 17 and Linux show the same invitation guidance. See the [illustrated instructions](manual/manual.pdf), pages 12–14.
- **Critical** A server with no clients or replicas still offers enrollment to anyone who can reach its HTTPS page. Protect that port and supervise the first admission. Membership grants full access to existing repositories.

### 0.1.71 · Compact invitation QR codes

- Update Android to build 16 before scanning new QR codes. The camera and photo picker also read earlier invitations. When no code is detected, Janus makes one more attempt on a locally sharpened frame.
- The first server page and an enrolled client's invitation panel display the same compact format. Each QR retains the full certificate, address, optional DNS name and one-time key. Installer pipes and the Hive admission protocol stay unchanged.
- **Critical** An unpaired server still grants the first visitor who redeems the invitation access to existing repositories. Restrict network access before removing the last peer. See the [manual](manual/manual.pdf), pages 4 and 11–14.

### 0.1.70 · First client by QR

- **CRITICAL** Restrict access to the server port before installing, upgrading or removing the last peer. With no configured clients or replicas, anyone who reaches the HTTPS root can join first and gain full access to existing repositories. The administrator must supervise enrollment. Use a trusted LAN, ZeroTier or a VPN mesh and block other routes.
- Scan the server QR directly in Janus for Android. The installer and QR page share one invitation. The first admission closes anonymous access. Offline peers still count. Removing the last peer reopens enrollment without deleting repositories.
- Android build 15 adds **Choose QR photo** alongside the live scanner. Select a screenshot or photo to join automatically. No new permissions. See the [manual](manual/manual.pdf), pages 4, 11 and 14.

### 0.1.69 · Android device name

- On Xiaomi, Redmi and POCO phones, Janus tries the locally readable phone name before the Android name and model. This affects the toolbar only. No additional permission is required.

### 0.1.68 · First browser access

- The private installer page opens Janus after certificate trust without a second device or a separate approval. Use `--enroll-client --first` for a new client or `--web-bootstrap --first` on an enrolled client with no paired browser.
- The private page grants full access once within ten minutes. Keep it private. The public certificate download grants no access. See the [installation guide](manual/manual.pdf).

### 0.1.67 · Browser certificates

- A private Hive can issue and renew Linux web certificates without public DNS. Use the trusted offline installer page to download Janus-CA.cer once per browser trust store. Keep the issuing server identity and configuration together for recovery.
- Client settings show the active certificate and renewal date. Choose Janus Hive, Let’s Encrypt, Tailscale, a custom ACME directory or existing certificate files. Browser approval no longer assumes a paired Android device.
- See the [updated installation guide](manual/manual.pdf) before enrollment.

### 0.1.66 · Direct updates and HTTPS enrollment

- Each Linux client and server downloads its own signed update from GitHub over HTTPS. No Git installation is required. Hive package forwarding, cached updates and the offline inbox are retired. Allow outbound HTTPS to `github.com` and `release-assets.githubusercontent.com`.
- Open the Linux client over HTTPS after updating. See the [installation guide](manual/manual.pdf) for certificate trust and browser approval.

#### Hive exclusions and Android device names

- After excluding a client, check the amber notice below the server or in **Host settings** under **Network members**. It clears when every configured replica reports all exclusions. Update all servers to enable confirmation.
- The Android toolbar shows the phone name from Android settings. It refreshes on return to Janus and falls back to the model if no name is available. Renaming a device does not change its membership.

#### HTTPS enrollment

- Excluding a client cancels every outstanding Hive invitation as each server applies the exclusion. An admission still waiting to be saved must pass the invitation check again.
- Start a new Hive in a private installation session. Open the one-use link to connect the first Linux client and browser. Later browsers request approval from a connected device. Local recovery uses a separate link.
- Linux serves the UI over HTTPS, supports explicitly selected private networks and reloads the site certificate automatically. Set up web trust before upgrading. Existing HTTP sessions require fresh approval.
- Android loads the bundled interface on a local HTTPS origin and exchanges messages inside the app without a browser port.

### 0.1.65 · Browser approval across a Hive

- On an enrolled Linux client, choose **Request access**. Open the blinking gear in **Client settings** on a trusted, connected Hive device, including Android build 10. Compare the six characters and choose **Yes** or **No** within two minutes. Only the requesting browser can redeem the result.
- Keep the local one-time code for initial trust and recovery. Approving a browser grants full access through the client. It does not enroll a device.
- Open the web UI by its selected Tailscale IP or a name resolving to that IP. Janus redirects the start page to the IP. The browser workstation needs no DNS registration. Keep the web port private.
- Update the clients and servers in the Hive. Reload existing tabs after the update.

### 0.1.64 · Direct connections and device membership

- Install matching server and client versions before creating a new invitation. New enrollments prove possession of the device key before admission. Existing clients keep their certificates.
- A client can change networks. The issuer may include its fully qualified system name as an additional direct route. Janus checks the enrolled certificate identity on every route. It never opens a router port.
- Linux now asks each browser to pair. Run `/opt/janusd/janusd --web-code` on the client as root or the Janus service account. Paste the code within two minutes. Use loopback, an SSH tunnel or the selected Tailscale interface. Keep port 8420 private.
- Revoked certificates are blocked and active connections closed. Replicas apply removals after synchronization. Update all servers.
- Android build 9 reconnects on network changes and foreground entry. Temporary outages preserve the selection, theme and unsaved work.

### 0.1.63 · Scan and join a Hive from the Android camera

- Android build 8 automatically reads a single invitation in the live camera view and starts joining. No shutter, saved photo, server preview or second confirmation. Camera access is requested when scanning. The QR code can be rotated.

### 0.1.62 · Show the remaining lifetime of a Hive invitation

- A green border recedes counterclockwise around the original black and white invitation code. A countdown shows the remaining minutes and seconds. Both follow the ten-minute window and update when the page becomes visible again.
- Android build 7 uses an adaptive launcher icon with a transparent Janus foreground and a dark green background. It reuses the existing artwork.

### 0.1.61 · Signal verified Android updates on the settings gear

- Android build 6 checks GitHub on startup, on every return to the foreground and every two minutes while visible. A pulsing gear indicates an installable update. Open Settings to install it. Manual checks remain available when no update is staged.

### 0.1.60 · Keep Android appearance settings across updates

- Android build 5 saves the theme and column widths on the phone, including before enrollment and when offline. Existing Hive preferences are imported when available.

### 0.1.59 · Photograph an invitation directly from Janus

- Show the QR code inline in the server settings. Open the system camera from the Android join screen. Read the invitation locally and review the server before joining. Android build 4 replaces the gallery picker.
- Keep the version check in the package builder. Test upgrades to a different release.

### 0.1.58 · Invite a phone with a QR code

- Display a single-use QR code in the existing server settings. Janus on Android can read it from a photo. Desktop clients can copy the invitation without displaying the secret as text.

### 0.1.57 · Finish backups when source files change

- Finish a backup when the source tree changes and every transmitted entry is complete. Expand the task to see the affected paths, change types and byte counts. Recurring tasks retain the next scheduled time.
- Verify the actual entry count, payload size and SHA-256 digest before completing an import. Update servers and clients together for the new JNB2 transfer format. Existing archives remain readable.

### 0.1.56 · Recover scheduled backup edits and interrupted imports

- Let Borg roll back cancelled uploads before closing its input. Bound stalled pipe writes and the wait for process exit. Recheck the index after both successful and interrupted imports.
- Defer inventory during active uploads. Let Borg verify and reclaim abandoned local locks on registered repositories during normal inventory. Preserve active locks.

- Restore the Save changes label for backup and restore edits. Save scheduled repository maintenance with Save host. Manual compaction still requires confirmation.
- Apply the saved start and repeat settings to enabled backup edits even when the browser omits the activation flag. Reject attempts to overwrite an existing definition without its current revision.
- On server startup, recover enabled backup edits saved without a run. A saved start time in the past or Now makes the backup due immediately. A future start time remains scheduled. Untouched copies, toggles, disabled tasks, restores and tasks with a recorded run are excluded.
- Reload open browser tabs before editing a restore. The server requires explicit activation for a restore edit that could overwrite files.

### 0.1.55 · Task scheduling and backup size

- Save and activate edits to enabled backup and restore tasks in one transaction. The runner follows the selected start and repeat schedule. Saving a restore with Now can replace existing files.
- Keep copies, disabled tasks and new restores inactive. Notify the runner after a committed activation and use the next deadline for scheduled work.
- Read the published folder and file sizes for the selected repository and client. Count only missing source paths locally during preview. Verify the live tree at backup time.
- Verify release of the database setup lock before closing MariaDB and MySQL sessions.

### 0.1.54 · Database adapters and server setup

- Select PostgreSQL, MariaDB, MySQL 8.4 or SQLite for all catalog, index and task operations on a server. A change of backend leaves existing data in place.
- Provision missing databases and tables with one service account per server. SQLite stores both areas in one private local file.
- Roll back failed catalog publications before releasing the writer. Verify each generation and close database sessions cleanly.

**Upgrade from 0.1.53** — Convert the three PostgreSQL connections to one login, transfer ownership and update the server credential before activation. See pages 15–16 of the manual. The client configuration is unchanged.


### 0.1.53 · Client web interfaces

- Select one or more network interfaces in Client settings. New clients without a configured binding listen on all interfaces. Existing address and Tailscale bindings stay in effect until explicitly changed. Only expose the UI on trusted networks.
- Optimize the complete release executable with cross-crate link-time optimization and one code generation unit per crate on both Linux targets.

### 0.1.52 · Managed Borg 2 repositories

- Create encrypted repositories on Borg 2.0.0b25 and export the recovery key to private server storage.
- Remove repository quotas from server settings and creation on both Borg series. Older settings remain readable.
- Verify the Borg 2 repository identity, locks and encrypted key before deleting managed storage and clearing its catalog. Keep existing registrations separate.

### 0.1.51 · Repository deletion

- Keep the repository name and statistics visible above the deletion warning. Keep both confirmation controls together, including in narrow panes.
- Delete managed repositories in place after validating their identity and clearing the catalog. No intermediate directory move or Trash access is required.

### 0.1.50 · Managed repository removal

- Keep the current selection and task definition when creating a repository.
- Permanently delete a Janus-managed repository, its archives, key export and catalog entries on confirmation. Reuse the name after deletion. An old confirmation cannot delete a replacement.
- Apply the [catalog functions](janusd/sql/indexer/README.md#managed-deletion) before deleting managed repositories. Previously trashed and externally registered repositories retain their existing policy.

### 0.1.49 · Task activity and cleanup

- Show Repo Busy until the destination accepts a backup. Start transfer timing after admission and show a dash when ETA is unavailable.
- Animate the Janus logo for active tasks on the focused server, including restores. Respect reduced motion.
- Add optional daily cleanup for completed one-time tasks. Zero days keeps them indefinitely.

### 0.1.48 · Bounded buffering for Borg imports

- Feed smaller Borg pipes from a fixed pool of reusable blocks. Use direct writes if the worker or pool cannot be prepared. Never replay data after an import starts.

### 0.1.47 · Task summaries and Borg input

- Scroll a running task summary only when the text exceeds the available width. Stop as soon as it fits.
- Request a 4,194,304-byte Borg input pipe on Linux. Retry with 1,048,576 bytes if necessary and keep the original pipe if both attempts fail.

### 0.1.46 · Linux backup imports

- Request a 1,048,576-byte pipe for Borg input on Linux. Keep larger pipes and continue with the original capacity if resizing fails.
- Enforce warning-free Rust and Svelte checks before release.

### 0.1.45 · Alpine backup imports

- Probe the built-in mimalloc allocator for Borg 2 imports on musl. Fall back before reading the stream and preserve explicit allocator settings.

### 0.1.44 · Whole file rates

- Display whole files per second in task summaries, details and transfer statistics. Show positive rates below one as <1.

### 0.1.43 · Decimal units and task ETA

- Use whole bytes, decimal sizes and MB/s across the web interface. Size filters use decimal units too.
- Show estimated transfer time remaining in the task header, based on the average since start.

### 0.1.42 · Borg 2 indexing and task visibility

- Index Borg 2.0.0b25 by archive ID. Apply janusd/sql/indexer/borg2.sql before enabling it on an existing catalog.
- Enable Borg 2 backup tasks, scope the task list to the focused server and show averages since task start.

### 0.1.41 · Native updates and indexing

- Accept both GitHub release asset paths and report failed online checks when no newer signed package is available.
- Default to 900 seconds between index checks. Preserve explicit intervals.

### 0.1.40 · Draft consistency

- Silently discard stale drafts on catalog generation changes. Keep saved tasks and archives.

### 0.1.38 · Native Linux updates

- Download signed GNU and musl builds from the same GitHub release.
- Verify the build target before activation and check service recovery on OpenRC.
- Pair servers using public identities and announce verified peers to enrolled clients.
- Document Alpine server and client installation and release verification.

### 0.1.34 · Hive invitations

- Create invitation keys from the gear beside a server in **Servers**.
  The server being edited issues the key, regardless of workspace focus.

### 0.1.31 · Archive retention

- Run Auto-Prune as the same service account for every repository. Remove owner lists and account switching.

### 0.1.30 · Backup destinations and cursor feedback

- Back up to any registered Borg 1.4 repository. Remove the per-repository backup list and UI permission checks.

- Show an arrow over static text while keeping it selectable. Reserve the text cursor for editable fields.
- Use the same padding for task navigation in the editor and in new tasks.

### 0.1.29 · Consistent task navigation

- Match the back buttons to Details in new and edited tasks, including arrow size and hover feedback.

### 0.1.28 · Task details

- Label the next step Details when creating and editing a restore task.

### 0.1.27 · Inline repository removal

- Show the Trash icon on hover and focus on every repository. Use the
  same cancel and commit buttons as Tasks. Include original bind mounts in
  the server Trash lifecycle with an identity check before each move.

### 0.1.26 · Borg storage owners

- Verify all configured storage owners and launch Borg using each data directory's
  owner in the isolated retention unit. Preserve current Ceph permissions.

### 0.1.25 · Managed repositories and server retention

- Add the plus button to Repositories and open Backup after creating an encrypted repository.
- Protect active streams and saved tasks. Confirm a managed repository name before moving it to Trash.
- Configure backup compression, concurrency, timeouts, quota, archive pruning and Trash retention in Host settings.
- Verify every configured repository before applying scheduled retention. Auto-Prune defaults to off.

### 0.1.24 · Consistent task cards and repository feedback

- Match task and repository backgrounds. Limit the progress fill to active transfers.
- Pulse each repository when its completed check advances between status samples.

### 0.1.23 · Client backups and named tasks

- Send file and directory backups to an explicit Borg 1.4 destination. Publish only
  after the complete binary upload. Trigger a catalog check after commit.
- Keep optional names on new, edited and copied tasks, including minimized cards.
- Report client TCP connection time and allow an immediate check of the selected server.
- Use common panel controls and close the column separators at the Tasks boundary.

### 0.1.22 · Servers heading

- Share the Servers label between the expanded panel and its collapsed rail.
  Keep the tree icon and align the selection and resize hints.

### 0.1.21 · Consistent transition timing

- Use a shared 550 ms duration for highlights, page turns, reveals, progress changes
  and easing the task ticker in and out. Keep continuous motion at its
  previous speed and honor reduced motion.

### 0.1.20 · Host selection

- Extend the existing host selection and hover colors through the settings gear.

### 0.1.19 · Finish task progress smoothly

- Keep the last live reading while retrieving the final task state. Continue
  the background fill through completion without a flash of Preparing.

### 0.1.18 · Host settings, subtree metrics and compact tasks

- Edit host settings in the Hive over the existing authenticated connection.
  Follow the server's next index check with a countdown in Repositories.
- Show logical sizes, file counts and backup dates. Materialize subtree
  timestamps alongside counts and sizes, including after removals.
- Start each task card compact. Show a background fill with a clipped wave
  and scroll transfer data only during a run. Respect reduced motion.
- Before upgrading, apply the folder clock migration and set up a dedicated
  writable settings directory on servers that should accept edits.

### 0.1.17 · Live server configuration and task rates

- Reload changed server TOML, retain working settings on failure and
  expose four cumulative journal levels. Drain active restore requests.
- Show file and byte rates per task below the task list header.
  Pulse the active repository icon and slow the task page transition.

### 0.1.16 · Incremental server indexing

- Check local Borg 1.4 inventories at startup and on a configurable timer.
  Import missing archive metadata using binary PostgreSQL COPY.
- Reuse shared blocks, recover staged archives after interruption and
  publish the tree, search data and selection totals together.
- Report indexer status in the Workspace. Keep restore pins tied to their
  original inventory when a later backup appears.

### 0.1.15 · Restore runner and task cards

- Edit and duplicate into a separate selection. Confirm deletion inline,
  disable or re-enable schedules and reject stale task updates.
- Start, schedule and stop independent restores. Persist task state on
  the owning server and display per-task progress and transfer rates.
- Read pinned Borg 1.4 entries over the authenticated daemon connection.
  Use the directory index to resolve a selected subtree and distinguish
  catalog timeouts from invalid selections.
- Publish files on the client with atomic replacement of regular files
  after successful transfer. Serialize overlapping destinations.

### 0.1.11 · Filesystem navigation

- Start at the client filesystem root for backup and restore. Browse
  home directories with elevated read and search access on the Debian
  client. Keep the web process under the service account.
- Select destinations independently of current write access. Plan a
  nested folder without creating it and reopen it in the same draft.

### 0.1.10 · Client path picker

- Browse approved local folders inline. Filter each directory, page
  through results and select multiple backup files and folders.
- Choose one writable restore directory. Keep manual path editing and
  discard unconfirmed picker changes on cancel.

### 0.1.9 · Graphical task schedules

- Slide between file selection and destination settings in the task
  column. Keep selection, filters and scroll position intact.
- Add weekday and monthly schedules, a visual five-field cron editor
  and an optional synchronized text field. Save the first run and
  subsequent recurrence separately. Execution remains deferred.

### 0.1.8 · Server-owned client state

- Retrieve the enrolled device's layout directly from its configured server.
  Replicate preferences between configured servers without a leader.
- Store drafts and saved task definitions on the selected server. Save
  changes automatically, including an explicitly cleared draft.
- Remove the SQLite dependency and client configuration database option.
- Keep the repository highlight and per-repository selection count.
  Confirm a server switch during editing inline.
- Add catalog browsing, generation pins, filters, server and client
  telemetry, signed Linux updates and separate task definition storage.
  Execution remains deferred.

### Design drafts

- Define a single janusd executable with server and client profiles. Enrollment gives a client access to every server in its Janus network.
- Specify incremental binary metadata reads, typed SQL adapters, atomic catalog publication and durable restore references. Keep the existing mockup layout.

### Added

- Run the server by default and the Svelte UI with `janusd --client` from one executable.
- Configure named Borg servers, version selection and repository links. Scope the workspace to the focused server and keep client settings in the toolbar.
- Collect process telemetry in both profiles. Install the built client assets with the Debian development service.

- janus_borg: Borg subprocess skeleton – dual series pins (1.4.x / 2.0.0b), series-dispatched listing subcommands (list/repo-list), bounded line streaming with persistent buffered readers, cancel ladder (SIGTERM → grace drain → SIGKILL → reap), version probing; stub test matrix plus env-gated live tests

### Added

- janusd crate skeleton, janus_kv canonical KV store API (get/put/delete/exists/paged prefix-scan with cursor, atomic write_batch), SQLite reference adapter (WAL, busy-timeout), integration tests (tranche R-1).
- axum HTTP/REST skeleton (health, cfg get/put/list) (tranche R-2)
- janus_cfg: typed Janus self-configuration (cfg/ keyspace) over the canonical KV store API with schema_version validation
- HTTP integration tests via tower oneshot
- janus_repo: repo objects (repo/ keyspace) with location scheme validation (file/ssh/sftp/borg), secret references, strict schema; shared name validation (janus_ident)
- REST: GET/PUT/DELETE /api/repos and /api/repos/{name}
- HTTP integration tests for repo CRUD
