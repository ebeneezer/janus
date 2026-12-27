// SPDX-License-Identifier: GPL-3.0-or-later
use std::{
	env, fs,
	io::{BufRead, BufReader},
	net::TcpListener,
	process::{Child, Command, Stdio},
};

pub(super) fn isolate() -> bool {
	if env::var_os("JANUS_PAIR_TEST_CHILD").is_some() {
		assert_eq!(env::var("JANUSD_CONFIG").unwrap(), "./mobile.toml");
		return false;
	}
	let dir = tempfile::tempdir().unwrap();
	let exe = fs::canonicalize(env::var_os("JANUS_TEST_BINARY").unwrap()).unwrap();
	let status = Command::new(env::current_exe().unwrap())
		.args(["--ignored", "mobile_server_pair"])
		.current_dir(dir.path())
		.env("JANUS_TEST_BINARY", exe)
		.env("JANUS_PAIR_TEST_CHILD", "1")
		.env("JANUSD_CONFIG", "./mobile.toml")
		.env("TOKIO_WORKER_THREADS", "2")
		.status()
		.unwrap();
	assert!(status.success());
	true
}

pub(super) struct Node(Child);
impl Drop for Node {
	fn drop(&mut self) {
		let _ = self.0.kill();
		let _ = self.0.wait();
	}
}
pub(super) fn create(name: &str) -> (Node, String) {
	use std::os::unix::fs::DirBuilderExt;
	fs::DirBuilder::new().mode(0o700).create(name).unwrap();
	let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
	let dir = fs::canonicalize(name).unwrap();
	let mut n = Node(
		Command::new(env::var_os("JANUS_TEST_BINARY").unwrap())
			.args(["--create-hive", name, &addr.to_string()])
			.current_dir(name)
			.env("CREDENTIALS_DIRECTORY", &dir)
			.env("JANUSD_CONFIG", dir.join("janusd.toml"))
			.stdout(Stdio::piped())
			.spawn()
			.unwrap(),
	);
	let mut key = String::new();
	BufReader::new(n.0.stdout.take().unwrap()).read_line(&mut key).unwrap();
	assert!(!key.is_empty());
	(n, key.trim().to_owned())
}
