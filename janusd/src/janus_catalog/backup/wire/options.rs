// SPDX-License-Identifier: GPL-3.0-or-later
//! Optional fields above the POSIX mode bits.
pub(crate) const LINK: u32 = 1 << 31;
pub(crate) const ATTRS: u32 = 1 << 30;
pub(crate) const FIRST: u32 = 1 << 29;
pub(crate) const LIMIT: usize = 1 << 20;
pub(crate) const MAX_VALUE: usize = 65536;
pub(crate) fn allowed(key: &[u8]) -> bool {
	key.starts_with(b"user.")
		&& key.len() > 5
		&& key.len() <= 255
		&& !key.contains(&0)
		&& !key.contains(&b'=')
		&& !key.contains(&b'\n')
		&& std::str::from_utf8(key).is_ok()
}
