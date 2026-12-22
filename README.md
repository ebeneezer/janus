# Janus

<p align="center"><img src="docs/assets/janus-repo-logo-400.png" width="200" alt="Janus logo — two faces looking back and forth, symbolizing backup and restore"></p>

Janus is a web interface for exploring [Borg Backup](https://www.borgbackup.org/)
archives. Its file tree shows the latest occurrence of each path. A restore job
keeps the exact version the user picked, even when a new backup arrives.

## Development status

Pre-alpha. One Rust executable runs the server by default. With
`--client` it serves the Svelte 5 UI. The client loads device settings
from its configured server. The file tree, version history, metadata
filters, multi-repository selections, drafts and task definitions use
server-side storage. The client can schedule and run concurrent restores from
a Borg 1.4 server. A new run replaces regular files at the selected target.
Borg 1.4 servers can [index in the background](packaging/systemd/indexer.md)
with PostgreSQL. [Server settings and logging](packaging/systemd/configuration.md)
can be adjusted while the daemon runs. Backup execution remains pending.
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
systemd. Production targets Linux. Use loopback by default. For a dedicated tailnet test machine, see the
[Debian development unit](packaging/systemd/README.md).

```sh
cd janusd
cargo test --locked
cargo run --locked -- --bind 127.0.0.1:8420
```

The default mode probes local Borg at startup and exposes `/api/server`.
To run the client instead, build and install the static assets as described
in the [Debian guide](packaging/systemd/README.md), then start
`janusd --client`. The default web root is `/var/www/janus`. Override
it with an absolute `JANUSD_WEB_ROOT`. Set `JANUSD_HOST` for the toolbar.
The workspace lists only the selected host’s repositories. Use the
toolbar gear for client settings.

Both profiles expose health and process telemetry. Only the client
serves the browser application. Supply the client endpoint through
`JANUSD_PEERS` and its identity through systemd credentials. The client
loads settings over the same authenticated channel as repository metadata.
No local client database is opened. Hover over the client name for its
telemetry. The server's version and CPU appear in the Workspace.

## Deployment model

One Rust program, **janusd**, runs with a host-specific service profile.
Each Borg host runs the server profile with local access to its repositories.
A Janus installation can manage multiple servers, including several on the
same host. Each server selects Borg 1.4 or 2.x for its repositories.
The planned client filesystem service will enforce local access and carry
out restores on each participating machine. See the [architecture](docs/contracts/ARCHITECTURE.md)
and [restore rules](docs/contracts/TASKFRAMEWORK.md).

## Trust model

[First release decision](docs/decisions/0001-network-trust.md). A Janus network
is a closed unit. Every member can perform every Janus operation throughout
the network after a single enrollment. Nonmembers have no access. Use separate Janus networks for
separate trust domains. The target design uses the existing web service
for user interactions. Indexers write directly through an in-process SQL
adapter. The prototype uses provisioned TLS identities between daemons. Limit browser access to trusted test devices. Automatic enrollment is pending.

## Contracts

[Architecture](docs/contracts/ARCHITECTURE.md) · [Data model](docs/contracts/DATAMODEL.md) ·
[Code style](docs/contracts/CODESTYLE.md) · [User experience](docs/contracts/WORKFLOW.md) ·
[Task framework](docs/contracts/TASKFRAMEWORK.md)

## License

[GPL-3.0-or-later](LICENSE)
