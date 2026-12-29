// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tar::EntryType::{Block, Char, Fifo};

#[test]
fn metadata_stream() {
	for (mode, kind) in [(0o010600, Fifo), (0o060660, Block), (0o020600, Char)] {
		let mut data = b"JNB4".to_vec();
		item(&mut data, b"node", mode, 0);
		if kind != Fifo {
			data.extend(8u32.to_be_bytes());
			data.extend(257u32.to_be_bytes());
		}
		item(&mut data, b"after", 0o100600, 1);
		data.push(42);
		let mut tar = Vec::new();
		assert_eq!(transfer(&mut finish(data, 2, 1).as_slice(), &mut tar).unwrap(), (1, 1));
		let mut archive = tar::Archive::new(tar.as_slice());
		let mut items = archive.entries().unwrap();
		let e = items.next().unwrap().unwrap();
		assert_eq!((e.header().entry_type(), e.size()), (kind, 0));
		if kind != Fifo {
			assert_eq!(e.header().device_major().unwrap(), Some(8));
			assert_eq!(e.header().device_minor().unwrap(), Some(257));
		}
		let mut payload = Vec::new();
		items.next().unwrap().unwrap().read_to_end(&mut payload).unwrap();
		assert_eq!(payload, [42]);
	}
}

#[test]
fn reject_invalid_nodes() {
	for (mode, size) in [
		(0o010600, 1),
		(0o060660, 1),
		(0o020600, 1),
		(0o140600, 0),
		(0o060600, 0),
	] {
		let mut data = b"JNB4".to_vec();
		item(&mut data, b"node", mode, size);
		data.extend(u64::MAX.to_be_bytes());
		assert!(transfer(&mut finish(data, 1, size).as_slice(), &mut Vec::new()).is_err());
	}
}
