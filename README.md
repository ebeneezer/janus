<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus

<p align="center"><img src="docs/assets/janus-repo-logo-400.png" width="200" alt="Janus logo — two faces looking back and forth, symbolizing backup and restore"></p>

Janus is a web interface for exploring [Borg Backup](https://www.borgbackup.org/)
archives. Its file tree shows the latest occurrence of each path. A restore job
keeps the exact version the user picked, even when a new backup arrives.

[User manual (PDF)](manual/manual.pdf) · [LaTeX build instructions](manual/README.md)

## Development status

Pre-alpha. One Rust executable runs the server by default. With
`--client` it serves the Svelte 5 UI. The client loads device settings
from its configured server. The file tree, version history, metadata
filters, multi-repository selections, drafts and task definitions use
server-side storage. The client can schedule and run concurrent restores from
a Borg 1.4 server. A new run replaces regular files at the selected target.
Borg 1.4 and 2.0.0b25 servers can [index in the background](packaging/systemd/indexer.md)
with PostgreSQL. [Server settings and logging](packaging/systemd/configuration.md)
can be adjusted while the daemon runs. See [backup support and limits](packaging/systemd/backup.md).
See [restore setup and current limits](packaging/systemd/restore.md). See the [device settings decision](docs/decisions/0003-client-state.md)
and [signed Linux updates](packaging/update/README.md).

## Architecture decisions

- Run the indexer alongside Borg. Read archive metadata locally through a
  version-specific binary reader. Keep the Borg CLI for operational tasks
  and explicit compatibility paths.
- Expose a normalized relational catalog through one typed Rust interface.
  PostgreSQL is the reference adapter. Other SQL engines can provide their own bulk loaders.
- Reconcile the complete archive inventory. Read only missing or replaced
  archives, and publish a consistent generation atomically. Preserve every
  occurrence, including unchanged files, without copying file contents.
- Keep Svelte 5, TypeScript and Vite for the browser. The client serves
  the static build. WebSocket task updates are planned.

## Running the current daemon

Use stable Rust with edition 2024 support. Local development works without
systemd. Production targets Linux. Use loopback for local tests. For a dedicated tailnet test machine, see the
[Debian development unit](packaging/systemd/README.md).

```sh
cd janusd
cargo test --locked
cargo run --locked -- --bind 127.0.0.1:8420
```

The default mode probes local Borg at startup and exposes `/api/server`.
Build the Svelte UI before compiling the release. The binary embeds the
UI and icon. For a local test run `janusd --client --bind 127.0.0.1:8420`.
A new client without a binding serves plain HTTP on all interfaces on
port 8420. Anyone with access can control the client. Restrict access to
trusted networks before starting. Choose **Client settings → Web UI interfaces**
to change the selection. The Servers pane
accepts a single-use invitation. The client discovers other servers from
authenticated peers and loads settings over the same connection. No local
client database is opened. Both profiles expose health and telemetry.
See the [installation and troubleshooting guide](packaging/systemd/README.md).

## Experimental macOS builds

The [macOS workflow](.github/workflows/macos.yml) on `janus/macos` builds
the embedded web UI and Rust binary natively for Apple Silicon and Intel.
Each job runs Clippy, the workspace tests and a local HTTP check on
`lo0`. Download the matching artifact from a successful run. Extract
`janusd.tar.gz` and use `./janusd --client --bind 127.0.0.1:8420` for
a local trial. The binaries have no Developer ID signature or notarization.
Automatic package updates remain Linux-only.

To run at boot without a login, choose one LaunchDaemon role per Mac.
From the extracted directory, run one of the following commands as an
administrator. Replace `USER` with an existing local, non-root service
account and `NAME` with the server name.

- **Client** — `sudo ./janusd --bootstrap client USER --local`. Open
  <http://127.0.0.1:8420/>. Keep `--local` unless all networks are trusted.
  Omitting it exposes the client over plain HTTP on all interfaces.
- **Server** — `sudo ./janusd --bootstrap server USER NAME`. Check
  local status at <http://127.0.0.1:8421/api/server>. Configure Borg, PostgreSQL, a
  service identity and TLS trust before connecting to a Hive. Enroll a trusted
  peer before binding to an address outside loopback.

Check the service with `sudo launchctl print system/io.github.ebeneezer.janusd`. See
[page 15 of the manual](manual/manual.pdf#page=15) for paths, credentials
and service control.

## Task activity

The [Neurons icon](assets/janus%20neurons.webp) in the upper left animates while a backup or restore runs on the focused server. The web client generates the pulses locally. Reduced motion keeps the logo still. **Repo Busy** indicates that another Janus backup holds the repository. Transfer rates and ETA exclude the wait.

In the server settings, **Task cleanup** controls retention of completed one-time tasks. Zero days disables cleanup. The server checks at midnight UTC. Archives, restored files and recurring tasks are unaffected.

## Deployment model

One Rust program, **janusd**, runs with a host-specific service profile.
Each Borg host runs the server profile with local access to its repositories.
A Janus installation can manage multiple servers, including several on the
same host. Each server detects the version of its local Borg executable. The version
is read-only. See [server configuration](packaging/systemd/configuration.md).
The planned client filesystem service will enforce local access and carry
out restores on each participating machine. See the [architecture](docs/contracts/ARCHITECTURE.md)
and [restore rules](docs/contracts/TASKFRAMEWORK.md).

## Trust model

[First release decision](docs/decisions/0001-network-trust.md). A Janus network
is a closed unit. Every member can perform every Janus operation throughout
the network after a single enrollment. Nonmembers have no access. Use separate Janus networks for
separate trust domains. The target design uses the existing web service
for user interactions. Indexers write directly through an in-process SQL
adapter. The prototype uses provisioned TLS identities between daemons. Limit browser access to trusted test devices. New clients can join with a single-use key.

## Contracts

[Architecture](docs/contracts/ARCHITECTURE.md) · [Data model](docs/contracts/DATAMODEL.md) ·
[Code style](docs/contracts/CODESTYLE.md) · [User experience](docs/contracts/WORKFLOW.md) ·
[Task framework](docs/contracts/TASKFRAMEWORK.md)

## License

[GPL-3.0-or-later](LICENSE)
