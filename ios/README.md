<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus for iPhone

Android is the reference for Janus mobile behavior. Start mobile changes there.
Keep the Svelte screens, Hive protocol, Android QR decoder, ticket validation,
in-process credentials and session guard shared. Limit iOS changes to platform
integration. Keep the Android installer out of the iOS interface.

The UIKit scene hosts WKWebView with a nonpersistent website data store.
The initial request carries a random header to the private loopback server.
The Android session guard checks Host, Origin and the session cookie.
The camera input sends one bounded grayscale frame over this same loopback
connection. Janus decodes it locally. Review the issuer before joining.
The only settings file is Library/Application Support/Janus/janusd.toml
in the application container. Its directory is excluded from device backups.

## Verification

On Janus-Dev, build web/ with npm ci and npm run build. From janusd/ run
the following with the stable Rust toolchain.

~~~console
cargo fmt --all -- --check
cargo test --locked --features android-preview,ios-preview --example janus-android --example janus-ios --test language --test web
~~~

Push janus/ios to run the ARM64 simulator and device jobs on GitHub Actions.
The simulator job installs the app, launches it twice and checks the visible
invitation controls using screen recognition. The artifacts contain zipped
app bundles and simulator screenshots. The device build has no provisioning
profile or distribution signature. It cannot be installed directly on a phone.

Before distribution, verify camera permission, cancellation, retake, invalid
and expired invitations, explicit confirmation, mTLS enrollment, server
discovery and catalog browsing on a provisioned iPhone. Check membership
and appearance after an upgrade. No backup or restore runner is started.
