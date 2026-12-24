// SPDX-License-Identifier: GPL-3.0-or-later
//! Subscribe separately so an unreachable host cannot delay another host.
use super::{Hub, Remote, directory, notice};
use tokio::time::{Duration, sleep};

pub(super) async fn listen(h: Hub, name: String, p: Remote) {
	let mut after = 0;
	let mut delay = 1;
	loop {
		let update = notice::next(&p, after).await;
		if update.as_ref().ok() == Some(&after) {
			continue;
		}
		let refreshed = directory::discover(&h, &name).await.unwrap_or(false);
		match update {
			Ok(revision) if refreshed => {
				after = revision;
				delay = 1;
			}
			Ok(_) => {
				// The new server may still be receiving the device certificate.
				after = 0;
				sleep(Duration::from_secs(delay)).await;
				delay = (delay * 2).min(15);
			}
			Err(_) => {
				// Older servers only provide the directory.
				after = 0;
				sleep(Duration::from_secs(15)).await;
			}
		}
	}
}
