// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};

// The envelope only checks ZIP framing. Android parses the manifest.
const APK: &[u8] = b"PK\x03\x04abcdefghijklmnopqrstuvwxyz0123456789";

#[test]
fn authenticates_the_entire_packet() {
	let pair = Ed25519KeyPair::generate().unwrap();
	let der = pair.to_pkcs8().unwrap();
	let key = pair.public_key().as_ref().try_into().unwrap();
	let mut packet = sign(APK, der.as_ref(), 42).unwrap();
	assert_eq!(verify(&packet, key, 41), Some((42, APK)));
	for current in [42, 43] {
		assert_eq!(verify(&packet, key, current), None);
	}
	assert!(verify(&packet, &[1; 32], 1).is_none());
	for i in 0..packet.len() {
		assert!(verify(&packet[..i], key, 1).is_none());
		packet[i] ^= 1;
		assert!(verify(&packet, key, 1).is_none());
		packet[i] ^= 1;
	}
	packet.push(0);
	assert!(verify(&packet, key, 1).is_none());
	assert!(sign(APK, b"invalid", 42).is_none());
}

#[test]
fn rejects_signed_wrong_target_version_or_payload() {
	let pair = Ed25519KeyPair::generate().unwrap();
	let key = pair.public_key().as_ref().try_into().unwrap();
	let reject = |target: &[u8], version: u64, apk: &[u8]| {
		let message = [target, &version.to_be_bytes(), apk].concat();
		let signed = [pair.sign(&message).as_ref(), &message].concat();
		assert!(verify(&signed, key, 0).is_none());
	};
	reject(b"janusd/linux-x86_64/v1\0", 2, APK);
	reject(b"janusd/android-arm64-v8a/v1\0", 2, APK);
	reject(b"janusd/android-arm64-v8a-preview/v1\0", 2, APK);
	for v in [0, 2_100_000_001, (1 << 32) + 42] {
		reject(TARGET, v, APK);
	}
	for data in [&APK[..0], &APK[..29], &APK[1..]] {
		reject(TARGET, 2, data);
	}
	let mut apk = APK.to_vec();
	apk.resize(LIMIT - HEADER, 0);
	assert!(valid(&apk, 2_100_000_000));
	apk.push(0);
	assert!(!valid(&apk, 2));
}
