// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reject(cmd: &mut Command) {
	let mut child = cmd.spawn().unwrap();
	until(5, || child.try_wait().unwrap().is_some());
	let out = child.wait_with_output().unwrap();
	assert!(!out.status.success());
	assert!(out.stdout.is_empty());
}

#[test]
#[ignore = "isolated Linux installer"]
fn never_overwrite_installation() {
	let l = lab();
	let addr = port();
	let mut cli = command(&l, &addr);
	let legacy = "name='one'\n";
	l.write(SETTINGS, legacy);
	reject(&mut cli);
	assert_eq!(l.text(SETTINGS), legacy);
	assert!(!l.p(BUNDLE).exists());
	fs::remove_file(l.p(SETTINGS)).unwrap();
	symlink(l.p("missing"), l.p(SETTINGS)).unwrap();
	reject(&mut cli);
	assert!(!l.p(BUNDLE).exists());
	fs::remove_file(l.p(SETTINGS)).unwrap();
	let (server, _) = launch(&l);
	let initial = l.text(BUNDLE);
	drop(server);
	fs::remove_file(l.p(SETTINGS)).unwrap();
	reject(&mut cli);
	assert!(!l.p(SETTINGS).exists());
	assert_eq!(l.text(BUNDLE), initial);
}

#[test]
#[ignore = "isolated Linux installer"]
fn require_private_installer_channel() {
	let l = lab();
	reject(command(&l, &port()).env("JOURNAL_STREAM", "1:1"));
	reject(command(&l, &port()).stdout(Stdio::null()));
	fs::set_permissions(l.p("one"), fs::Permissions::from_mode(0o755)).unwrap();
	reject(&mut command(&l, &port()));
	assert!(!l.p(SETTINGS).exists());
	assert!(!l.p(BUNDLE).exists());
}

#[test]
#[ignore = "isolated Linux installer"]
fn occupied_listener_leaves_no_installation() {
	let l = lab();
	let used = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
	reject(&mut command(&l, &used.local_addr().unwrap().to_string()));
	assert!(!l.p(SETTINGS).exists());
	assert!(!l.p(BUNDLE).exists());
}
