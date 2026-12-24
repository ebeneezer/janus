// SPDX-License-Identifier: GPL-3.0-or-later
use super::{super::tests::frame, *};

fn payload() -> Vec<u8> {
	let mut bytes = frame(b"dir/\xff");
	let size = BLOCK * (COUNT + 2) + 17;
	bytes.truncate(bytes.len() - 7);
	for offset in [12, 44] {
		bytes[offset..offset + 8].copy_from_slice(&(size as u64).to_be_bytes());
	}
	bytes.extend((0..size).map(|n| (n % 251) as u8));
	bytes.extend(b"DONE");
	bytes
}

#[test]
fn queued_and_direct_match_across_pool_reuse() {
	let bytes = payload();
	let mut normal = Vec::new();
	let mut staged = Vec::new();
	let counts = send(&mut bytes.as_slice(), &mut normal, true, || panic!()).unwrap();
	let result = queued(&mut bytes.as_slice(), &mut staged, blocks::open(), || panic!())
		.unwrap()
		.unwrap();
	assert_eq!(result, counts);
	assert!(staged == normal);
}

#[test]
fn no_pool_leaves_input_untouched() {
	let bytes = frame(b"dir/item");
	let mut input = bytes.as_slice();
	let mut out = Vec::new();
	assert!(queued(&mut input, &mut out, None, || panic!()).is_none());
	assert_eq!(input.len(), bytes.len());
	assert!(out.is_empty());
	assert_eq!(direct(&mut input, &mut out).unwrap(), (1, 3));
}

#[test]
fn downstream_failure_unblocks_encoder_without_replay() {
	let bytes = payload();
	let mut target = [0u8; 123];
	let mut input = bytes.as_slice();
	assert!(
		queued(&mut input, &mut target.as_mut_slice(), blocks::open(), || {})
			.unwrap()
			.is_err()
	);
	assert!(!input.is_empty());
}

#[test]
fn truncated_input_never_commits() {
	let mut bytes = payload();
	bytes.pop();
	let mut aborted = false;
	assert!(send(&mut bytes.as_slice(), &mut std::io::sink(), false, || aborted = true).is_err());
	assert!(aborted);
}
