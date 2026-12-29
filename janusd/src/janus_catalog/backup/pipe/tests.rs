// SPDX-License-Identifier: GPL-3.0-or-later
use super::frames::transfer;
use aws_lc_rs::digest::{SHA256, digest};
use std::io::Read;
mod compression;
mod validation;

fn item(data: &mut Vec<u8>, path: &[u8], mode: u32, size: u64) {
	for n in [path.len() as u32, mode, 10, 20] {
		data.extend(n.to_be_bytes());
	}
	data.extend(1234567890123456789i64.to_be_bytes());
	data.extend(size.to_be_bytes());
	data.extend(path);
}

fn finish(mut data: Vec<u8>, items: u64, total: u64) -> Vec<u8> {
	data.extend(0u32.to_be_bytes());
	let sum = digest(&SHA256, &data);
	data.extend(items.to_be_bytes());
	data.extend(total.to_be_bytes());
	data.extend(sum.as_ref());
	data.extend(b"DONE");
	data
}

/// Encode one regular file independently of the streaming sender.
pub(super) fn frame(path: &[u8], body: &[u8]) -> Vec<u8> {
	let mut data = b"JNB4".to_vec();
	let size = body.len() as u64;
	item(&mut data, path, 0o100644, size);
	data.extend(body);
	finish(data, 1, size)
}

#[test]
fn raw_path_payload_and_identity() {
	let mut out = Vec::new();
	let name = b"dir/\xff";
	let data = frame(name, b"abc");
	assert_eq!(transfer(&mut data.as_slice(), &mut out).unwrap(), (1, 3));
	assert!(out.ends_with(&[0; 1024]));
	let mut tar = tar::Archive::new(out.as_slice());
	let mut items = tar.entries().unwrap();
	let mut e = items.next().unwrap().unwrap();
	assert_eq!(e.path_bytes().as_ref(), name);
	assert_eq!(e.header().uid().unwrap(), 10);
	assert_eq!(e.header().gid().unwrap(), 20);
	let mut bytes = Vec::new();
	e.read_to_end(&mut bytes).unwrap();
	assert_eq!(bytes, b"abc");
	assert!(items.next().is_none());
}
mod links;
mod special;
