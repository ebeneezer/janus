// SPDX-License-Identifier: GPL-3.0-or-later
//! Test cancellation with the same executable and no temporary scripts.
use janusd::janus_borg::{BorgChild, BorgCmd, BorgSeries};
use std::{
	env,
	os::unix::process::ExitStatusExt,
	time::{Duration, Instant},
};
use tokio::signal::unix::{SignalKind, signal};

#[tokio::test]
#[ignore = "subprocess for the cancellation tests"]
async fn receiver() {
	let Ok(mode) = env::var("JANUS_TEST_TERM") else { return };
	let mut term = signal(SignalKind::terminate()).unwrap();
	println!("\nready");
	term.recv().await.unwrap();
	if mode == "ignore" {
		std::future::pending::<()>().await;
	}
}

async fn child(series: BorgSeries, mode: &str) -> BorgChild {
	let bin = env::current_exe().unwrap();
	let mut cmd = BorgCmd::new(bin.to_str().unwrap(), series).build();
	cmd.args(["--exact", "receiver", "--ignored", "--nocapture"])
		.env("JANUS_TEST_TERM", mode);
	let mut child = BorgChild::spawn(cmd).unwrap();
	loop {
		let line = child.next_stdout_line().await.unwrap().expect("receiver stopped");
		if line == "ready" {
			return child;
		}
	}
}

#[tokio::test]
async fn cancel_graceful_terminates_before_grace() {
	let mut child = child(BorgSeries::V1_4, "exit").await;
	child.set_grace(Duration::from_secs(2));
	let started = Instant::now();
	assert!(child.cancel().await.unwrap().success());
	assert!(started.elapsed() < Duration::from_secs(2));
}

#[tokio::test]
async fn cancel_stubborn_escalates_to_sigkill() {
	let mut child = child(BorgSeries::V2_0B, "ignore").await;
	child.set_grace(Duration::from_millis(300));
	let started = Instant::now();
	assert_eq!(child.cancel().await.unwrap().signal(), Some(9));
	assert!(started.elapsed() >= Duration::from_millis(300));
}
