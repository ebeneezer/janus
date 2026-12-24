// SPDX-License-Identifier: GPL-3.0-or-later
//! Subscribe separately so an unreachable host cannot delay another host.
use super::{Hub, Remote, directory, notice};
use tokio::time::{Duration, sleep};

pub(super) async fn listen(h: Hub, name: String, p: Remote) {
	let mut after = 0;
	let mut retry = true;
	loop {
		let update = notice::next(&p, after).await;
		if retry || update.as_ref().ok() != Some(&after) {
			retry = !directory::discover(&h, &name).await.unwrap_or(false);
		}
		match update {
			Ok(revision) => after = revision,
			Err(_) => {
				// Older servers only provide the directory.
				after = 0;
				sleep(Duration::from_secs(15)).await;
			}
		}
	}
}
