// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn packed_names_match_sorted_raw_bytes() -> Result<()> {
	let names = vec![b"a".to_vec(), b"a\n".to_vec(), b"\xff".to_vec()];
	for input in [names, Vec::new()] {
		let mut seen = Vec::new();
		Names::Packed(Arc::new(input.join(&0u8))).visit(|n| {
			seen.push(n.as_bytes().to_vec());
			Ok(())
		})?;
		assert_eq!(seen, input);
	}
	Ok(())
}
