<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Native Linux releases

Version: 1.1.0
Status: FREIGEGEBEN (maintainer decision for the native distribution change only)

Publish two separately signed Linux x86-64 packages from one source revision
in one public GitHub release. Debian uses glibc and systemd. Alpine uses
musl and OpenRC. Each build contains both profiles. Select the matching
package automatically. Each Linux client and server checks GitHub directly over
HTTPS. Hive membership and connectivity play no part in update delivery.
Keep the private key on the signing host and provide the public
verification key separately. Reject incompatible targets and restore the
previous binary on startup failure. No platform compatibility layer is needed.
This decision does not approve other draft contracts.

## Defect verification

Binding maintainer decision for every reported defect. Apply the
[defect acceptance requirements](../../AGENTS.md#defect-acceptance-before-delivery)
before release and verify the result after automatic activation. Build success,
unit tests and maintainer retesting cannot replace the original workflow.
