// SPDX-License-Identifier: GPL-3.0-or-later
//! A stalled Borg must not trap the encoder behind a full buffer indefinitely.
use std::{
	io::{Result, Write},
	time::Duration,
};
use tokio::{io::AsyncWriteExt, process::ChildStdin, runtime::Handle, time::timeout};

pub(super) struct Input<'a> {
	pub stdin: ChildStdin,
	pub idle: Duration,
	pub rt: &'a Handle,
}
impl Write for Input<'_> {
	fn write(&mut self, data: &[u8]) -> Result<usize> {
		self
			.rt
			.block_on(async { timeout(self.idle, self.stdin.write(data)).await? })
	}
	fn flush(&mut self) -> Result<()> {
		Ok(())
	}
}

#[tokio::test]
async fn stalled_reader_releases_the_writer() {
	use janusd::janus_borg::BorgChild;
	let mut cmd = tokio::process::Command::new("sleep");
	cmd.arg("15").stdin(std::process::Stdio::piped());
	let mut child = BorgChild::spawn(cmd).unwrap();
	let stdin = child.take_stdin().unwrap();
	let worker = tokio::task::spawn_blocking(move || {
		let mut pipe = Input {
			stdin,
			idle: Duration::from_millis(150),
			rt: &Handle::current(),
		};
		let block = [1; 65536];
		loop {
			if let Err(e) = pipe.write_all(&block) {
				return e;
			}
		}
	});
	let result = timeout(Duration::from_secs(3), worker).await;
	child.cancel().await.unwrap();
	assert_eq!(result.unwrap().unwrap().kind(), std::io::ErrorKind::TimedOut);
}
