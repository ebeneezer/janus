// SPDX-License-Identifier: GPL-3.0-or-later
use std::{fs, path::Path};

pub(super) struct Public([u8; 32]);

impl Public {
	pub fn load(path: &Path) -> Result<Self, super::super::BoxError> {
		let der = fs::read(path)?;
		let key = der
			.strip_prefix(&[0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00])
			.ok_or("invalid Ed25519 public key")?;
		Ok(Self(key.try_into()?))
	}
	pub fn verify(&self, data: &[u8]) -> Option<u64> {
		super::envelope::verify(&self.0, super::platform::TARGET, data)
	}
}
#[test]
fn rejects_unsigned() {
	let key = Public([1; 32]);
	assert_eq!(key.verify(b"bad"), None);
	let mut data = vec![0u8; 64];
	data.extend_from_slice(b"janusd/linux-x86_64/v1\0abcdefgh");
	assert_eq!(key.verify(&data), None)
}
