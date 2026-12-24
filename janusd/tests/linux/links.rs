// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
fn links() -> Vec<(&'static str, Vec<u8>)> {
	vec![
		("rel", b"././\xc3\xa4".to_vec()),
		("absolute", b"/etc/passwd".to_vec()),
		("up", b"../outside//foo".to_vec()),
		("cycle", b"cycle".to_vec()),
		("broken", b"missing".to_vec()),
		("raw", b"x\xfe".to_vec()),
		("long", [b"./".repeat(70), b"x\xff".to_vec()].concat()),
	]
}
pub(super) fn create(l: &Lab) {
	let time = Timespec {
		tv_sec: 1_600_000_000,
		tv_nsec: 123_456_789,
	};
	let times = Timestamps {
		last_access: time,
		last_modification: time,
	};
	for (name, bytes) in links() {
		let path = l.p("src").join(name);
		symlink(std::ffi::OsStr::from_bytes(&bytes), &path).unwrap();
		utimensat(CWD, path, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
	}
}
pub(super) fn check(dir: &Path) {
	for (name, bytes) in links() {
		let path = dir.join(name);
		assert_eq!(fs::read_link(&path).unwrap().as_os_str().as_bytes(), bytes, "{name}");
		let t = path.symlink_metadata().unwrap().modified().unwrap();
		assert_eq!(
			t.duration_since(UNIX_EPOCH).unwrap().as_nanos(),
			1_600_000_000_123_456_789,
			"{name}"
		);
	}
}
