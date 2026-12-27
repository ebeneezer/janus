// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{
	io::{BufRead, BufReader},
	os::unix::fs::PermissionsExt,
};
mod admission;
mod browser;
mod fence;
mod lifecycle;
mod qr;
mod race;
mod web_ca;
const SETTINGS: &str = "server.toml";
const BUNDLE: &str = "one/identity";
const JOIN: &str = "client/join";

fn lab() -> Lab {
	let l = Lab::new();
	l.mkdir("one");
	for dir in ["one", ""] {
		fs::set_permissions(l.p(dir), fs::Permissions::from_mode(0o700)).unwrap();
	}
	l
}

fn command(l: &Lab, addr: &str) -> Command {
	create(l, "one", addr)
}

fn create(l: &Lab, name: &str, addr: &str) -> Command {
	let mut cmd = l.daemon("one", SETTINGS);
	cmd.args(["--create-hive", name, addr])
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());
	cmd
}

fn launch(l: &Lab) -> (Node, V) {
	launch_as(l, "one")
}

fn launch_as(l: &Lab, name: &str) -> (Node, V) {
	let addr = port();
	let mut server = Node {
		child: create(l, name, &addr).spawn().unwrap(),
		cookie: None,
		ca: None,
		addr,
	};
	let mut stdout = BufReader::new(server.child.stdout.take().unwrap());
	let (tx, rx) = std::sync::mpsc::channel();
	std::thread::spawn(move || {
		let mut line = String::new();
		stdout.read_line(&mut line).unwrap();
		tx.send(line).unwrap();
	});
	let line = rx.recv_timeout(Duration::from_secs(10)).unwrap();
	assert!(!line.is_empty(), "installer failed");
	for path in [BUNDLE, SETTINGS] {
		assert_eq!(fs::metadata(l.p(path)).unwrap().permissions().mode() & 0o777, 0o600);
		assert!(!l.text(path).contains(line.trim()));
	}
	assert!(l.text(SETTINGS).contains("hive_founded = false"));
	(server, json!(line.trim()))
}

fn client(l: &Lab, file: &str) -> Node {
	l.write(file, "");
	l.start("", file, port(), true)
}
