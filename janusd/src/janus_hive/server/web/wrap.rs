// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use aws_lc_rs::{
	aead::{AES_256_GCM, Aad, Nonce, RandomizedNonceKey},
	hkdf::{HKDF_SHA256, Salt},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rcgen::KeyPair;

pub(super) fn secret() -> Result<Vec<u8>> {
	let pem = crate::janus_catalog::secret::read("key.pem")?;
	let key = rustls_pemfile::private_key(&mut pem.as_slice())?.ok_or("missing server key")?;
	Ok(key.secret_der().to_vec())
}

fn cipher(secret: &[u8]) -> Result<RandomizedNonceKey> {
	let prk = Salt::new(HKDF_SHA256, b"Janus Hive Web CA v1").extract(secret);
	let mut key = [0; 32];
	prk.expand(&[b"janusd issuer key wrapping"], &AES_256_GCM)?
		.fill(&mut key)?;
	Ok(RandomizedNonceKey::new(&AES_256_GCM, &key)?)
}

pub(super) fn seal(secret: &[u8], root: &str, key: &KeyPair) -> Result<String> {
	let mut data = key.serialize_der();
	let nonce = cipher(secret)?.seal_in_place_append_tag(Aad::from(root.as_bytes()), &mut data)?;
	Ok(STANDARD.encode([nonce.as_ref().as_slice(), &data].concat()))
}

pub(super) fn open(secret: &[u8], root: &str, value: &str) -> Result<KeyPair> {
	let mut data = STANDARD.decode(value)?;
	let (nonce, body) = data.split_at_mut_checked(12).ok_or("invalid issuer key")?;
	let nonce = Nonce::try_assume_unique_for_key(nonce)?;
	let der = cipher(secret)?.open_in_place(nonce, Aad::from(root.as_bytes()), body)?;
	Ok(KeyPair::try_from(&*der)?)
}

#[test]
fn seal_is_bound_to_device_and_root() {
	let key = KeyPair::generate().unwrap();
	let s = seal(b"a", "root", &key).unwrap();
	assert_ne!(s, seal(b"a", "root", &key).unwrap());
	assert!(open(b"b", "root", &s).is_err());
	assert!(open(b"a", "other", &s).is_err());
	let mut bytes = STANDARD.decode(s).unwrap();
	bytes[20] ^= 1;
	assert!(open(b"a", "root", &STANDARD.encode(bytes)).is_err());
}
