// SPDX-License-Identifier: GPL-3.0-or-later
use super::words;

pub(super) fn add(c: &mut Vec<u8>) {
	fn method(c: &mut Vec<u8>, name: u16, locals: u16, code: &[u8]) {
		let n = code.len() as u16;
		words(c, &[1, name, name + 1, 1, 5, 0, 12 + n, 1, locals, 0, n]);
		c.extend(code);
		words(c, &[0, 0]);
	}
	method(c, 3, 1, &[0x2a, 0xb7, 0, 24, 0xb1]); // super()
	method(c, 6, 1, &[4, 0xac]); // onCreate
	words(c, &[0x101, 8, 9, 0]); // public native openFile
	method(c, 10, 2, &[0x12, 25, 0xb0]); // getType
	method(c, 13, 6, &[1, 0xb0]); // query
	method(c, 15, 3, &[1, 0xb0]); // insert
	method(c, 17, 4, &[3, 0xac]); // delete
	method(c, 19, 5, &[3, 0xac]); // update
	words(c, &[0]);
}
