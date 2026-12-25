// SPDX-License-Identifier: GPL-3.0-or-later
//! Keep the grace period in force through process exit, even without output pipes.
use super::{child::BorgChild, error::Error};
use nix::{
	sys::signal::{Signal, killpg},
	unistd::Pid,
};
use std::process::ExitStatus;
use tokio::time::timeout;

impl BorgChild {
	/// Ask Borg to roll back and release its locks before escalating and reaping.
	pub async fn cancel(&mut self) -> Result<ExitStatus, Error> {
		if let Some(status) = self.done {
			return Ok(status);
		}
		let status = if let Some(status) = self.child.try_wait()? {
			status
		} else {
			self.signal(Signal::SIGTERM);
			let grace = self.grace;
			let exit = async {
				if let Err(e) = self.drain().await {
					tracing::warn!(%e,"Borg output interrupted during cancellation");
				}
				self.child.wait().await
			};
			match timeout(grace, exit).await {
				Ok(status) => status?,
				Err(_) => {
					tracing::warn!("Borg did not exit within grace period, forcing termination");
					self.signal(Signal::SIGKILL);
					self.child.wait().await?
				}
			}
		};
		self.done = Some(status);
		Ok(status)
	}

	fn signal(&self, sig: Signal) {
		if let Some(pid) = self.child.id()
			&& let Err(e) = killpg(Pid::from_raw(pid as i32), sig)
		{
			tracing::warn!(%e,pid,"Borg process group signal failed");
		}
	}
}
