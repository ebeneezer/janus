<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0002 · Janus Hive enrollment

**Proposal recorded on 22 December 2026. Implementation deferred.**

A *Janus Hive* is the working name for a single Janus network of servers
and clients. Each Hive has a symbolic name that people can recognize.
A Hive can contain many Borg hosts, each with several repositories.
Its name alone gives no access.

## Proposed join process

1. The joining device specifies the Hive name and proves possession of a
   long, randomly generated enrollment secret.
2. At least one existing member server of that Hive must validate the
   proof and confirm admission. A client acting alone cannot admit a
   new member. Without confirmation the device remains outside the Hive.
3. Once admitted, the device has all Janus application rights throughout
   that Hive under the [accepted trust model](0001-network-trust.md).
   Membership is verified automatically on subsequent connections.
   Changing servers or opening a repository requires no further prompt.

Only server instances of `janusd` use the catalog backend. Joining a Hive
does not distribute database credentials. Clients connect to server
instances and obtain their repository inventory from them.

## Server configuration

In server mode, `janusd` keeps the Hive name and key in its protected
local TOML file, `/etc/janusd.toml`. The proposed fields are `[hive]`,
`name` and `key`. Restrict read access to the service and host administrator.
Never expose the configured key in inventory responses, diagnostics,
telemetry or source control. No server-side SQLite store is permitted.
The development TLS certificates and SQL credentials serve separate
purposes and are independent of this proposed Hive key.

## Client settings

Use the existing top-right gear to open **Client settings**. Add a **Janus
Hive** section alongside **Appearance** on that same page. Enter the symbolic
Hive name and enrollment key here. Leave the middle Workspace for the focused
server’s repositories.

The proposed form should mask the key during entry and clear the input after
submission. Show the Hive name and membership state when returning to settings.
Keep secrets out of theme preferences, browser storage, URLs, logs and
telemetry. Storage and rotation of any long-lived device credential remain
part of the future enrollment design.

## Deferred decisions

The maintainer suggested a long key, mentioning SHA as an example. The
precise mechanism is open. A hash function by itself is not a join protocol.
Decide how the first server creates a Hive, how proofs are issued and
verified, how servers learn about admissions and revocations, and how to
rotate or expire credentials. Define stable device identities for server-side
telemetry per client without relying on IP addresses or display names.

The restricted development connection between two test systems is separate
from this proposal. It does not implement Hive enrollment.
