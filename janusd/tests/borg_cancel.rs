// SPDX-License-Identifier: GPL-3.0-or-later

//! Cancel ladder against TERM-respecting and stubborn stub children.

use std::os::unix::process::ExitStatusExt;
use std::time::{Duration, Instant};

use janusd::janus_borg::{BorgChild, BorgCmd, BorgSeries};

// Avoid executing script files while a concurrent child may still hold a writable descriptor.
fn child_with_trap(series: BorgSeries, trap: &str) -> BorgChild {
	let body = format!("trap '{trap}' TERM\necho ready\nwhile true; do sleep 0.05; done");
	BorgChild::spawn(BorgCmd::new("/bin/sh", series).arg("-c").arg(&body).build()).unwrap()
}

#[tokio::test]
async fn cancel_graceful_terminates_before_grace() {
	let mut child = child_with_trap(BorgSeries::V1_4, "exit 0");
	assert_eq!(child.next_stdout_line().await.unwrap().as_deref(), Some("ready"));
	child.set_grace(Duration::from_secs(2));
	let started = Instant::now();
	let status = child.cancel().await.unwrap();
	assert!(status.success());
	assert!(
		started.elapsed() < Duration::from_secs(2),
		"took {:?}",
		started.elapsed()
	);
}

#[tokio::test]
async fn cancel_stubborn_escalates_to_sigkill() {
	let mut child = child_with_trap(BorgSeries::V2_0B, "");
	assert_eq!(child.next_stdout_line().await.unwrap().as_deref(), Some("ready"));
	child.set_grace(Duration::from_millis(300));
	let started = Instant::now();
	let status = child.cancel().await.unwrap();
	assert_eq!(status.signal(), Some(9));
	assert!(started.elapsed() >= Duration::from_millis(300));
}
