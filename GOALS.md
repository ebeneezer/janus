<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# janusd project goals

Apply these goals to every change.

- **Maximum automation.** Maximize automation across the entire Janus project. Apply this goal to every component and workflow, from development and testing through builds, deployment, operation and maintenance. Automate repeatable work wherever possible while preserving security and required maintainer approvals.
- **Automatic manual updates.** Whenever a feature is introduced or changed, the assistant must update the English LaTeX user manual and any affected annotated screenshots without a separate maintainer request. Rebuild and review the PDF and commit it with the feature before release.
- **Maximum speed.** Optimize janusd for maximum speed. Measure performance on representative workloads.
- **Maximum security.** Encrypt all communication between janusd instances. Never fall back to plaintext.
- **Database performance.** Maximize throughput and minimize latency when communicating with the database backend.
- **Live configuration.** Avoid restarting any Janus service solely to apply configuration changes wherever possible. On Hive admission, notify all clients to refresh the server list automatically. Preserve the current selection and active work.
- **Current frameworks.** Use the latest stable releases of all direct Rust and web dependencies for each build. Stop if they cannot be verified or used.

## Protected infrastructure

- **Web user experience.** Preserve the UX of the web interface. Obtain the maintainer's approval before changing it.
- **Runtime files.** Before adding any file required to run the janusd core in either server or client mode, explain its purpose and why the existing files cannot serve it. Obtain explicit approval from the maintainer for each addition.
- **Minimum file count.** Minimize the files required for each running instance. Whenever an AI assistant identifies a way to reduce their number, present a concrete proposal to the maintainer with the expected reduction and trade-offs.

## Language contract

Rust and Svelte are the only approved implementation languages. Keep all
Janus runtime code, test harnesses, build and update tools free of Python.
Do not add scripts or embed interpreter calls. The existing Svelte UI uses
TypeScript for its component logic. Borg remains a separately installed
executable. Detect the series from the server's local Borg executable and
refuse mismatches. Keep the original Borg 1.4 server and its archives
separate from the Alpine Borg 2 test system.

## Verification

Use the production PostgreSQL server for database tests. Create disposable Janus test databases there with restricted test accounts. Never run fixtures against live application databases or start a separate SQL instance.


- Run the Cargo language contract test and check tracked files and launchers.
- Run the [Linux integration suite](janusd/tests/linux/README.md) with
  isolated repositories, TLS identities and databases. Verify concurrent
  restores, interrupted uploads, binary paths, exact link timestamps, block
  reuse and atomic publication. Never use production archives for tests.
- Follow the [update instructions](packaging/update/README.md) and verify
  signatures and rollback with disposable keys. The isolated updater uses
  the same janusd binary, removing one standalone file on migrated hosts.
- Verify admission on the existing test Hive. An isolated setup cannot establish successful enrollment. Clean up generated test data after each run.
- Keep the Hive test with two running clients. New servers must appear on
  both clients without restarting a service or changing the active server.
