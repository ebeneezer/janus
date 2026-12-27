// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn command(l: &Lab, n: &Node, action: &str) -> Command {
	let mut cmd = l.daemon("", FIRST);
	cmd.args([action, "--first", n.addr.rsplit_once(':').unwrap().1])
		.stdin(Stdio::piped())
		.stderr(Stdio::piped());
	cmd
}

pub(super) fn issue(l: &Lab, n: &Node, invite: Option<&str>) -> String {
	let action = if invite.is_some() { "--enroll-client" } else { BOOT };
	let file = tempfile::tempfile().unwrap();
	for private in [false, true] {
		let stdout = if private {
			Stdio::piped()
		} else {
			file.try_clone().unwrap().into()
		};
		let mut cli = command(l, n, action).stdout(stdout).spawn().unwrap();
		if let Some(key) = invite
			&& let Err(err) = writeln!(cli.stdin.take().unwrap(), "{key}")
		{
			assert!(!private && err.kind() == std::io::ErrorKind::BrokenPipe);
		}
		let out = cli.wait_with_output().unwrap();
		assert_eq!(out.status.success(), private);
		let err = String::from_utf8_lossy(&out.stderr);
		assert!(!err.contains("#first="));
		let html = String::from_utf8(out.stdout).unwrap();
		if let Some(key) = invite {
			assert!(!err.contains(key) && !html.contains(key));
		}
		if !private {
			assert_eq!(file.metadata().unwrap().len(), 0);
			continue;
		}
		assert!(html.starts_with("<!doctype html>") && !html.contains("PRIVATE KEY"));
		let ca = n.hive_ca();
		let data = ca.lines().filter(|s| !s.starts_with('-')).collect::<String>();
		assert!(html.contains(&format!("data:application/pkix-cert;base64,{data}\"")));
		let prefix = format!("href=\"https://{}/#first=", n.addr);
		let token = html.split_once(&prefix).unwrap().1.split('"').next().unwrap();
		assert!(token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit()));
		assert!(!err.contains(token) && !l.text(FIRST).contains(token));
		return token.to_owned();
	}
	unreachable!()
}
