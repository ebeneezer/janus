// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn release_full_block_and_reuse_binary_prefix() -> Result<()> {
	let mut rows = Rows::default();
	let mut name = Vec::new();
	let a = Stamp {
		bytes: u64::MAX,
		fingerprint: 42,
	};
	let b = Stamp {
		bytes: 42,
		fingerprint: u64::MAX,
	};
	let first = vec![0xfe; u16::MAX as usize];
	let second = vec![0xff; LIMIT - 2 * HEADER - first.len()];
	rows.push(0, &first, a)?;
	rows.push(0, &second, b)?;
	rows.push(2, b"x", a)?;
	assert_eq!(rows.blocks.len(), 2);
	assert!(rows.pop(&mut name) == Some(a));
	assert_eq!(name, first);
	assert!(rows.pop(&mut name) == Some(b));
	assert_eq!(name, second);
	assert_eq!(rows.blocks.len(), 1);
	assert!(rows.pop(&mut name) == Some(a));
	assert_eq!(name, b"\xff\xffx");
	assert!(rows.blocks.is_empty());
	assert!(rows.pop(&mut name).is_none());
	Ok(())
}
