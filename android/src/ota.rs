// SPDX-License-Identifier: GPL-3.0-or-later
//! Signed ARM64 Android updates.
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};

/// Separate download for installations using the project application ID.
pub const ASSET: &str = "janusd-android-arm64-v8a-v2.janus";
const TARGET: &[u8] = concat!("janusd/", env!("JANUS_ANDROID_ID"), "/arm64-v8a/v1\0").as_bytes();
const HEADER: usize = 64 + TARGET.len() + 8;

/// Maximum download including the signature, target and version.
pub const LIMIT: usize = 32 * 1024 * 1024;

fn valid(apk: &[u8], version: u32) -> bool {
	(1..=2_100_000_000).contains(&version)
		&& (30..=LIMIT - HEADER).contains(&apk.len())
		&& apk.starts_with(b"PK\x03\x04")
}

/// Authenticate a newer preview without copying the APK. The installer
/// must check the APK's package name, signing identity and version code.
pub fn verify<'a>(packet: &'a [u8], key: &[u8; 32], current: u32) -> Option<(u32, &'a [u8])> {
	let (sig, message) = packet.split_at_checked(64)?;
	let (code, apk) = message.strip_prefix(TARGET)?.split_first_chunk::<8>()?;
	let version = u32::try_from(u64::from_be_bytes(*code)).ok()?;
	if version <= current || !valid(apk, version) {
		return None;
	}
	UnparsedPublicKey::new(&ED25519, key).verify(message, sig).ok()?;
	Some((version, apk))
}

/// Bind the APK to its application, ABI and versionCode.
#[cfg(any(test, not(target_os = "android")))]
pub fn sign(apk: &[u8], pkcs8: &[u8], version: u32) -> Option<Vec<u8>> {
	if !valid(apk, version) {
		return None;
	}
	let signer = aws_lc_rs::signature::Ed25519KeyPair::from_pkcs8(pkcs8).ok()?;
	let mut packet = Vec::with_capacity(HEADER + apk.len());
	packet.resize(64, 0);
	packet.extend_from_slice(TARGET);
	packet.extend(u64::from(version).to_be_bytes());
	packet.extend_from_slice(apk);
	let sig = signer.try_sign(&packet[64..]).ok()?;
	packet[..64].copy_from_slice(sig.as_ref());
	Some(packet)
}

#[cfg(test)]
#[path = "ota/tests.rs"]
mod tests;
