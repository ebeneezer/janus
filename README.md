# Janus

<p align="center"><img src="docs/assets/janus-repo-logo-400.png" width="200" alt="Janus logo — two faces looking back and forth, symbolizing backup and restore"></p>

Janus is a web interface for exploring [Borg Backup](https://www.borgbackup.org/)
archives. Its file tree shows the latest occurrence of each path. A restore job
keeps the exact version the user picked, even when a new backup arrives.

## Development status

Pre-alpha. The Rust daemon **janusd** runs an Axum/Tokio REST server, manages
local configuration and repository definitions in SQLite and has a Borg
subprocess layer. The [HTML mockup](docs/mockups/janus-ui-mockup.html) shows
the intended interface. The Svelte application, production indexer and SQL
catalog adapters are planned work.

## Architecture decisions

- Run the indexer alongside Borg. Read archive metadata locally through a
  version-specific binary reader. Keep the Borg CLI for operational tasks
  and explicit compatibility paths.
- Expose a normalized relational catalog through one typed Rust interface.
  PostgreSQL is the reference implementation target. SQLite exercises the
  same behavior. Another SQL engine can provide its own bulk loader.
- Reconcile the complete archive inventory. Read only missing or replaced
  archives, and publish a consistent generation atomically. Preserve every
  occurrence, including unchanged files, without copying file contents.
- Keep Svelte 5, TypeScript and Vite for the browser. The daemon will serve
  the static build and stream task status over WebSocket.

## Running the current daemon

Use stable Rust with edition 2024 support. Local development works without
systemd. Production targets Linux. Use loopback by default. For a dedicated tailnet test machine, see the
[Debian development unit](packaging/systemd/README.md).

```sh
cd janusd
cargo test --locked
cargo run --locked -- --bind 127.0.0.1:8420
```

The current API provides health, settings and repository definitions.
The server and client profiles described below are design targets.
A repository definition alone does not start a backup.

## Deployment model

One Rust program, **janusd**, runs with a host-specific service profile.
Each Borg host runs the server profile with local access to its repositories.
A Janus installation can manage multiple servers, including several on the
same host. Each server selects Borg 1.4 or 2.x for its repositories.
The client profile of the same program checks local access and performs
filesystem operations on each participating machine. Browsing the published catalog
works even if that client is offline. See the [architecture](docs/contracts/ARCHITECTURE.md)
and [restore rules](docs/contracts/TASKFRAMEWORK.md).

## Trust model

[First release decision](docs/decisions/0001-network-trust.md). A Janus network
is a closed unit. Every member can perform every Janus operation throughout
the network after a single enrollment. Nonmembers have no access. Use separate Janus networks for
separate trust domains. The target design uses the existing web service
for user interactions. Indexers write directly through an in-process SQL
adapter. The current prototype has no enrollment or access control. Limit access to trusted test devices.

## Contracts

[Architecture](docs/contracts/ARCHITECTURE.md) · [Data model](docs/contracts/DATAMODEL.md) ·
[Code style](docs/contracts/CODESTYLE.md) · [User experience](docs/contracts/WORKFLOW.md) ·
[Task framework](docs/contracts/TASKFRAMEWORK.md)

## License

[GPL-3.0-or-later](LICENSE)
