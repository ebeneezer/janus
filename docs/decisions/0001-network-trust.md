<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0001 · One trust boundary per Janus network

**Accepted for the first release on 22 December 2026.**

A Janus network is a closed unit. **Every member may perform every Janus
operation on every server, repository and participating client in that
network.** Nonmembers have no access. Use separate Janus networks wherever
different access rights are required.

## Consequences

- Enroll a device once. Verify membership automatically in the background.
  Navigating the forest, switching servers, accessing configuration and
  starting jobs never trigger another Janus sign-in or permission prompt.
- All members have equal application rights. There are no user, group,
  administrator, per-server, per-repository or per-item access levels.
  The server and client profiles of `janusd` select services to run.
- An ordinary LAN connection or knowledge of a URL does not prove membership.
  No membership crosses a network boundary. Revoking a member ends its access.
- A compromised member can affect every backup in its network. Keep separate
  trust domains independent, including credentials, jobs and catalogs.
- Local OS permissions, valid restore paths, archive integrity and collision
  handling remain execution constraints. They do not create Janus roles.
  No member needs a database login or an OS shell to use Janus.

## Acceptance checks

1. Enroll a client once, browse two servers and start jobs on both without
   another authentication prompt. Verify the same behavior after reconnect.
2. Exercise all Janus operation types with two different members on isolated
   test data. Both receive identical access.
3. Reject an unknown device, a revoked session and an enrolled member of
   another network, even when server names coincide.

This decision supersedes the previous application role checks in the
architecture, data model, task and workflow contracts. It approves this
access model only. The enrollment protocol remains a separate design choice.

The [Janus Hive enrollment proposal](0002-janus-hive.md) records a deferred approach to admission.
