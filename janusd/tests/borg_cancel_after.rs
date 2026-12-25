// SPDX-License-Identifier: GPL-3.0-or-later

//! Cancel after a finished child must be deterministic (no stray signal).

mod borg_common;
use std::{os::unix::process::ExitStatusExt, time::Duration};

use janusd::janus_borg::{BorgChild, BorgCmd, BorgSeries};

#[tokio::test]
async fn cancel_after_finish_is_deterministic() {
	let dir = borg_common::temp_dir("after");
	let bin = borg_common::stub_bor(&dir, "borg", "#!/bin/sh\nexit 7\n");
	let mut child = BorgChild::spawn(BorgCmd::new(bin.to_str().unwrap(), BorgSeries::V1_4).build()).unwrap();
	let err = child.finish().await.unwrap_err();
	assert!(err.to_string().contains('7'), "err: {err}");
	let status = child.cancel().await.unwrap();
	assert_eq!(status.code(), Some(7));
}

#[tokio::test]
async fn closed_outputs_do_not_disable_escalation() {
	let mut cmd = tokio::process::Command::new("sh");
	cmd.args(["-c", "trap '' TERM; echo ready; exec 1>&- 2>&-; exec sleep 15"])
		.stdout(std::process::Stdio::piped());
	let mut child = BorgChild::spawn(cmd).unwrap();
	child.set_grace(Duration::from_millis(150));
	assert_eq!(child.next_stdout_line().await.unwrap().as_deref(), Some("ready"));
	assert_eq!(child.next_stdout_line().await.unwrap(), None);
	let status = tokio::time::timeout(Duration::from_secs(2), child.cancel())
		.await
		.unwrap()
		.unwrap();
	assert_eq!(status.signal(), Some(9));
	assert_eq!(child.cancel().await.unwrap(), status);
}
