<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus Android ARM64 preview

Open the signed APK and paste a one-time Hive invitation. See the Android
page of the manual. The device needs network access to the issuing server.
The server pins its observed address and device certificate. Membership
grants the same Hive rights as any other client.

## Runtime

NativeActivity loads the Rust client and the platform WebView. The app opens
a random IPv4 loopback port. Only the initial WebView request has the random
bootstrap header. The private session cookie, Host and Origin checks guard
the local API. The invitation never enters a URL. The only Janus settings
file is janusd.toml in Android private storage. Do not clear app data.
The certificate is generated in process. The same Hive join, mTLS, discovery
and catalog code runs on Linux and Android. The Android preview does not
start the task runner or accept task changes.

## Rebuild on Janus-Dev

Use the ARM64 Rust target aarch64-linux-android, NDK r30, Android SDK 36,
Build Tools 37, a Java 21 runtime and zip on the build host. Make the build
tools and NDK LLVM bin directory available on PATH. Set ANDROID_JAR to
the absolute path of the API 36 android.jar. Set ANDROID_NDK_HOME,
CC_aarch64_linux_android and CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER
to the NDK directory and aarch64-linux-android28-clang respectively.
Set CXX_aarch64_linux_android to aarch64-linux-android28-clang++ and
AR_aarch64_linux_android to llvm-ar.

Keep the private preview keys outside the repository. JANUS_KEYS points
to their directory. It contains the APK signing keystore preview.p12,
its password file password and an independent PKCS#8 Ed25519 preview.der.
JANUS_ANDROID_PUBLIC_KEY is the absolute path of the matching 32-byte raw
public key. Keep both signing identities stable across preview updates.

Run npm ci and npm run build in web/. From janusd/ run the following
commands. Replace CODE with a strictly increasing integer for this package.

```console
cargo test --locked --example janus-android --test language --test web
cargo clippy --locked --target aarch64-linux-android --example janus-android -- -D warnings
cargo build --locked --profile preview --target aarch64-linux-android --example janus-android
cargo run --locked --example janus-apk -- CODE
```

The packager writes Janus-Preview.apk and janusd-android-arm64-v8a-preview.janus
under target/preview. Distribute the APK for first installs. The updater
looks for the signed envelope on the latest GitHub release. No Android
asset is published as part of a preview build. For an upgrade test, use
two consecutively numbered builds with the same keys. Verify rejection
of a modified package, cancellation and retained membership after upgrade.

## Next device checks

Test cold start, invalid and expired invitations, a valid invitation,
discovery of both servers, relaunch, rotation, keyboard and loss of network.
Check updating on a physical device before publishing. Next implement
user-selected document trees, scoped read/write access and Android-managed
transfers. Never map a document URI to an unrestricted filesystem path.
