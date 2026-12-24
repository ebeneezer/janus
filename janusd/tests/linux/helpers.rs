// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn entry(name: &str) -> String {
	format!("{DEF}/{}", name.repeat(32))
}
pub(super) fn port() -> String {
	std::net::TcpListener::bind("127.0.0.1:0")
		.unwrap()
		.local_addr()
		.unwrap()
		.to_string()
}
pub(super) fn pause(ms: u64) {
	std::thread::sleep(Duration::from_millis(ms))
}
#[track_caller]
pub(super) fn until(seconds: u64, mut ready: impl FnMut() -> bool) {
	let start = Instant::now();
	while !ready() {
		assert!(
			start.elapsed() < Duration::from_secs(seconds),
			"timeout after {seconds}s"
		);
		pause(75)
	}
}
pub(super) fn random(len: usize) -> Vec<u8> {
	let mut data = vec![0; len];
	fs::File::open("/dev/urandom").unwrap().read_exact(&mut data).unwrap();
	data
}
#[track_caller]
pub(super) fn output(cmd: &mut Command) -> Vec<u8> {
	let r = cmd.output().unwrap();
	assert!(
		r.status.success(),
		"{:?}: {}",
		cmd.get_program(),
		String::from_utf8_lossy(&r.stderr)
	);
	r.stdout
}
pub(super) fn decode(data: &[u8]) -> V {
	if data.is_empty() {
		V::Null
	} else {
		serde_json::from_slice(data).unwrap()
	}
}
