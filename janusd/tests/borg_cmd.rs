// SPDX-License-Identifier: GPL-3.0-or-later

//! Argument construction per series (print arguments in a real process).

use janusd::janus_borg::{BorgChild, BorgCmd, BorgSeries};

/// Spawns a command whose stdout echoes all argv lines; returns them.
async fn echo_argv(cmd: BorgCmd) -> Vec<String> {
	let mut child = BorgChild::spawn(cmd.build()).unwrap();
	let mut got = Vec::new();
	while let Some(line) = child.next_stdout_line().await.unwrap() {
		got.push(line);
	}
	child.finish().await.unwrap();
	got
}

/// Use POSIX printf to echo each argument without temporary executables.
fn echo_cmd(series: BorgSeries, args: Vec<&str>) -> BorgCmd {
	let mut cmd = BorgCmd::new("printf", series).arg("%s\n");
	for a in args {
		cmd = cmd.arg(a);
	}
	cmd
}

#[tokio::test]
async fn v1_repo_listing_args() {
	let cmd = echo_cmd(
		BorgSeries::V1_4,
		vec!["-r", "ssh://borg@gw.oldfire.de:22222/data/borg/repos/kayda"],
	)
	.repo_listing();
	assert_eq!(
		echo_argv(cmd).await,
		vec![
			"-r",
			"ssh://borg@gw.oldfire.de:22222/data/borg/repos/kayda",
			"list",
			"--json"
		]
	);
}

#[tokio::test]
async fn v2_repo_listing_uses_renamed_subcommand() {
	let cmd = echo_cmd(BorgSeries::V2_0B, vec!["-r", "/tmp/testrepo.borg"]).repo_listing();
	assert_eq!(
		echo_argv(cmd).await,
		vec!["-r", "/tmp/testrepo.borg", "repo-list", "--json"]
	);
}

#[tokio::test]
async fn v2_file_listing_with_aid_instance() {
	let cmd = echo_cmd(
		BorgSeries::V2_0B,
		vec!["-r", "/tmp/testrepo.borg", "list", "--json-lines"],
	)
	.archive("aid:9f1c");
	assert_eq!(
		echo_argv(cmd).await,
		vec!["-r", "/tmp/testrepo.borg", "list", "--json-lines", "aid:9f1c"]
	);
}
