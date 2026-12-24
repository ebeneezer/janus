<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Native Linux releases

Version: 1.0.0
Status: FREIGEGEBEN (maintainer decision for the native distribution change only)

Publish two separately signed Linux x86-64 packages from one source revision
in one public GitHub release. Debian uses glibc and systemd. Alpine uses
musl and OpenRC. Each build contains both profiles. Select the matching
package automatically and keep the existing Hive delivery path for compatible
hosts. Keep the private key on the signing host and provide the public
verification key separately. Reject incompatible targets and restore the
previous binary on startup failure. No platform compatibility layer is needed.
This decision does not approve other draft contracts.
