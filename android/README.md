<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus Android ARM64 preview

Install the signed APK. Tap **Photograph QR code** and use the system camera to capture the complete invitation on the enrolled client. Review the server name and address
before choosing **Join Hive**. Pasting a key is optional. See the Android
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

## System camera

Janus sends ACTION_IMAGE_CAPTURE with EXTRA_OUTPUT and a temporary grant for
one random URI. A non-exported ContentProvider accepts only the active URI
and duplicates an anonymous file descriptor. The full-size output remains
in private temporary storage. Janus ignores thumbnail data and accepts a
null result Intent on success. Cancellation, timeout and errors discard
the pending request. The app requests neither camera nor gallery access.

D8 compiles the generated NativeActivity and provider bridge classes.
The native client limits encoded size and dimensions, samples the photo
and reads a single QR code locally. Only the decoded invitation and server
details reach the WebView. Test cancellation, retake, an unreadable photo
and two codes in one frame. Confirm that joining requires a separate tap.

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
cargo test --locked --features android-preview --example janus-android --test language --test web
cargo clippy --locked --target aarch64-linux-android --features android-preview --example janus-android -- -D warnings
cargo build --locked --profile preview --target aarch64-linux-android --features android-preview --example janus-android
cargo run --locked --example janus-apk -- CODE
```

The packager writes Janus-Preview.apk and janusd-android-arm64-v8a-preview.janus
under target/preview. Attach the APK and signed envelope to the same Janus
release as the two native Linux assets. Use the existing GitHub latest
release URL and keep the Android asset name fixed. Android checks on startup, on return to the foreground
and every two minutes while visible. A matching release tag skips the automatic
package download. Manual checks also verify builds under the current tag.
A verified update stays in memory. The settings gear pulses and offers installation instead of the manual check.
The Android package manager handles installation. To test updates, use
two consecutively numbered builds with the same keys. Verify rejection
of a modified package, cancellation and retained membership after upgrade.

## Next device checks

Test cold start, invalid and expired invitations, a valid invitation,
discovery of both servers, relaunch, rotation, keyboard and loss of network.
Check updating on a physical device before publishing. Next implement
user-selected document trees, scoped read/write access and Android-managed
transfers. Never map a document URI to an unrestricted filesystem path.
