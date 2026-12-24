<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# janusd project goals

Apply these goals to every change.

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

Rust and Svelte are the only approved implementation languages.
Remove Python from the repository, including embedded scripts, tests,
packaging and updates. Add no new Python. Existing code below is migration
work. Keep working paths and test coverage until replacements pass.

## Proposed migration (pending maintainer review)

Baseline: 45 Python files. The following sequence is a proposal.

1. Port the 31 Linux test files to Rust integration tests. Build a shared
   test harness and compare results on disposable archives and databases.
2. Replace six packaging and updater files. Sign packages with a build-only
   Rust tool. Run updates as a separate janusd command under the existing
   isolated service. Test old and new packages, bad signatures, interrupted
   installs and rollback before retiring the updater script (one fewer
   installed file per host).
3. Replace eight embedded Python sources. Prototype a Rust Borg adapter
   against the existing external Borg installation. Compare restores (one
   file), backup streaming (two) and incremental indexing (five) separately.
   Require exact path bytes, archive IDs and ordinals, dangling symlinks,
   atomic publication, bounded memory and measured throughput. Benchmark
   binary PostgreSQL COPY and block reuse. Never write trial data to live
   repositories.
4. Check tracked sources, embedded commands, units and packages for Python
   and run the full suite. Distinguish external Borg internals from Janus
   code. Verify the scope of existing Svelte TypeScript before porting it.
