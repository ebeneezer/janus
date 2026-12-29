// SPDX-License-Identifier: GPL-3.0-or-later
use super::{frame, transfer};
use crate::janus_catalog::backup::wire::{Compression, Savings, decode};
use std::io::{self, Write};

fn encode(mode: Compression, body: &[u8]) -> Vec<u8> {
	let mut out = Vec::new();
	let stats = Savings::default();
	mode.encode(&mut out, &stats).unwrap().write_all(body).unwrap();
	assert_eq!(stats.factor().is_some(), mode != Compression::None);
	out
}
fn restore(data: &[u8]) -> super::super::Result<Vec<u8>> {
	let mut input = decode(data)?;
	let mut tar = Vec::new();
	transfer(&mut input, &mut tar)?;
	Ok(tar)
}
#[test]
fn all_modes_reconstruct_identical_tar() {
	let data = frame(b"file", &vec![42; 3 * 131072 + 1]);
	let mut expected = Vec::new();
	transfer(&mut &data[..], &mut expected).unwrap();
	for mode in [Compression::None, Compression::Lz4, Compression::Zstd] {
		let encoded = encode(mode, &data);
		assert_eq!(encoded.len() < data.len(), mode != Compression::None);
		assert_eq!(restore(&encoded).unwrap(), expected);
		assert!(restore(&encoded[..encoded.len() - 1]).is_err());
		let mut extra = encoded;
		extra.push(1);
		assert!(restore(&extra).is_err());
	}
}

#[test]
fn refuse_invalid_headers_and_corruption() {
	assert!(decode(&[3][..]).is_err());
	for mode in [Compression::Lz4, Compression::Zstd] {
		let data = frame(b"x", &[42; 5000]);
		let mut buf = encode(mode, &data);
		buf[9] ^= 0xff;
		assert!(restore(&buf).is_err());
		for n in [0, 1, 131073, u32::MAX] {
			buf[1..5].copy_from_slice(&n.to_be_bytes());
			assert!(restore(&buf).is_err());
		}
		let raw = encode(mode, b"x");
		assert_eq!(&raw[9..], b"x");
		let mut input = decode(&raw[..]).unwrap();
		assert_eq!(io::copy(&mut input, &mut io::sink()).unwrap(), 1);
	}
}
