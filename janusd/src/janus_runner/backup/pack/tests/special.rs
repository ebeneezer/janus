// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::os::unix::net::UnixListener;

#[test]
fn sockets_ignored_and_devices_never_read() -> Result<()> {
	let dir = tempfile::tempdir()?;
	let path = dir.path();
	let listener = UnixListener::bind(path.join("socket"))?;
	nix::unistd::mkfifo(&path.join("pipe"), nix::sys::stat::Mode::S_IRUSR)?;
	fs::write(path.join("regular"), b"abc")?;
	let sources = vec![path.to_str().unwrap().to_owned(), "/dev/null".into()];
	let m = Meter::default();
	let plan = Snapshot::scan(&sources, &m)?;
	assert_eq!((plan.count.items, plan.count.bytes), (4, 3));
	let mut buf = Vec::new();
	assert!(write(sources, plan, &m, &mut buf, false)?.is_none());
	assert!(buf.ends_with(b"DONE"));
	assert!(buf.windows(3).any(|p| p == b"abc"));
	assert!(!buf.windows(7).any(|p| p == b"/socket"));
	assert_eq!(m.bytes.load(std::sync::atomic::Ordering::Relaxed), 3);
	drop(listener);
	Ok(())
}
