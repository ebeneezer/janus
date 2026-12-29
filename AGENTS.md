<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus – Agent Instructions

Read [the project goals](GOALS.md) first and apply them to every change.
Maximize automation across the entire repository and throughout the project lifecycle.

## Mandatory delegation policy

Prefer subagents for independent work. Before starting parallel assignments,
separate them by objective, ownership, evidence and acceptance criteria.
Give each subagent a fresh context with the relevant maintainer decisions
and a clearly bounded scope. Keep dependent changes and final integration
under the lead agent's control. Review results before reporting completion.
Do not carry instructions from one workstream into another without checking
their scope. Resolve questions from the project goals, approved contracts
and existing maintainer decisions before asking. Apply settled decisions
autonomously. Ask only about a genuinely unresolved decision that requires
the maintainer, with a recommendation and its consequences.

## Before any implementation work

1. Read ALL contract documents under `docs/contracts/` first.
2. Verify the contracts are in status "FREIGEGEBEN" (approved).
   Do NOT implement against contracts in status "ENTWURF" (draft).
3. Present implementation proposals with churn estimates and risk assessment
   before writing code.

## Development host

Develop, build, lint and test Janus in `dev`, the Linux container on Proxmox.
From a workstation, connect with `ssh dev`. On `dev`, work directly in the
current Git worktree under `/home/idoc/Developer/`. Use the Mac only as a
control terminal. All macOS development, builds, tests and Clippy runs are
suspended until Dr. Raus explicitly authorizes their resumption.

## Performance tests

Use the real Janus client and at least 100 GB (100,000,000,000 bytes) of real source data per run. Verify the selected byte total before starting. Do not run direct Borg backups or use synthetic backup data.

## Release checks

Push all release commits to the affected GitHub branches before every publication, even without a version bump. Verify the remote commit IDs and release tag against the tested revisions. Stop publication on any mismatch.

Require zero warnings for every build. Keep warning denial enabled in both Cargo packages and in the web check. From `janusd/` on `dev`, run `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. Repeat Clippy with `--target x86_64-unknown-linux-musl` before `--` for Alpine. Run `npm run build` from `web/`. Fix the causes of warnings and repeat the checks before signing. Do not bypass diagnostics.

## Code conventions

- Backend: Rust (Edition 2024). See `docs/contracts/CODESTYLE.md`.
- Rust formatting: tabs only, tab size 3 (rustfmt.toml with hard_tabs).
- Handwritten source files have a hard limit of 2000 characters (raised from 1000 by the maintainer to avoid fragmentation), including whitespace and comments; refactor and split semantically into appropriately named modules/files before exceeding it. Generated and vendored files are exempt.
- Prefer table-driven dispatch over long `if`/`else if` chains where it clarifies control flow.
- Prioritize efficiency, code reuse, and minimal RSS; avoid unnecessary abstractions.
- No Janus identifier may start with an underscore; no reserved-identifier look-alikes.
- Naming: modules `janus_<topic>`, types PascalCase, functions/fields snake_case.
- Build system: cargo; `Cargo.lock` is committed.
- All public items require Rustdoc comments.
- Every file needs an SPDX license header.

## Architecture

- See `docs/contracts/ARCHITECTURE.md` for the component overview.
- The typed Rust catalog interface owns all relational catalog operations. Keep database-specific SQL and batch loading inside adapters. The single settings file on each machine is `/etc/janusd.toml`.
- **Protected infrastructure, by maintainer decision.** Keep application settings in this one TOML. No sidecar settings, environment files, unit overrides, local databases, standalone web assets or new installed files without an explicit maintainer decision. Units only start and contain processes. Keep secret storage and signed updates separate from editable settings. Check the installed file inventory and the journal after deployment.
- Task framework via `JanusTask` trait registry.
- Detect the local Borg series on each server. Never add a manual version switch. Keep binary metadata ingestion separate from version-specific CLI tasks. Never silently fall back across versions.
- Test the client and server profiles on Linux. Keep systemd, credential providers, file watching and platform paths at the edges. Preserve archive path bytes independently of the development filesystem.
- Use a single Rust executable and process name, `janusd`, with server and client profiles. The client profile enforces local filesystem policy. Keep the browser outside the filesystem trust boundary.
- Follow the [accepted trust model](docs/decisions/0001-network-trust.md). Membership grants all Janus operations within one network. Separate networks provide isolation.

## Working language and communication

- Follow the [language contract](GOALS.md#language-contract). Use Rust and Svelte. Do not add Python.

- Code, comments, commits: English.
- User-facing UI text, documentation, contract documents: English.
- Agent responses to the maintainer: German; address the maintainer formally as "Sie" or "Dr. Raus". Distanced, polite style is preferred.
- The maintainer is an experienced software engineer with multiple academic degrees in computer science and 45 years of programming experience across C, C++, Swift, Pascal, BASIC, assembly, and other languages. Omit trivial explanations and ask only substantive questions.
- Code-tranche approvals also authorize corrective changes within that tranche (transitively); do not request separate approval for in-scope corrections.
- The AI acts as the maintainer's advisor: explicitly identify risks and warnings, and offer relevant improvement recommendations instead of merely agreeing or implementing silently. Again: Distanced polite style is used.

## Defect acceptance before delivery

This is a binding maintainer decision for every reported defect, across all
components and platforms. The implementing agent owns verification. Never
delegate reproduction, regression testing or release acceptance to the maintainer.

- Before changing code, capture the observed behavior and expected result.
  Reproduce the failure on the affected version in isolation, preserving
  relevant saved data, permissions, configuration and lifecycle events.
- Fix the owner of the failed transition. Add an automated regression test
  that exposes the original defect and passes with the correction. Cover
  ordinary variants, negative cases and affected neighboring workflows.
- Replay the original user workflow through the real public interface and
  verify its final observable effect. For persisted state, test upgrade from
  the failing record and repeat the restart. Verify both the expected change
  and the absence of duplicate or unintended effects. A clean installation
  or a successful save alone cannot establish this.
- Exercise the release candidates on all affected supported targets before
  publication. Keep the test independent of manual workarounds. Never
  substitute a manual command for the automation under test. Use disposable
  environments for destructive scenarios. Preserve live data and authorization
  boundaries.
- Record the failing and passing evidence, scope and exclusions. An unresolved
  reproduction or failed required check blocks release. After automatic
  distribution, verify the installed versions and the affected workflow.
  Investigate failures and retest independently before reporting completion.


## Borg and catalog boundaries

Borg runs exclusively on the server. Use its native archive, repository,
retention and lock operations on the actual repository. Janus controls
jobs, validates access and transfers binary streams. Client filesystem
work stays inside the authorized source and destination.
Read archive information for the UI from the published SQL catalog.
Only the server indexer collects and reconciles archive metadata.
Route changes to the affected repository. Never run Borg per UI request
or repeat a file listing for restore selection. Verify identity at execution.
Changes to these responsibilities require the maintainer's approval.
