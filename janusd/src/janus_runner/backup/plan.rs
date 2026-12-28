// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Remote, Result};
use crate::janus_catalog::backup::wire::offer;

pub(super) async fn target(p: &Remote, repo: &str) -> Result<(String, bool)> {
	let route = format!("/api/backup/{repo}");
	let format = p
		.send(hyper::Request::get(&route), vec![])
		.await
		.map_err(|_| "Backup destination unavailable.")?;
	if format != offer(false) && format != offer(true) {
		return Err("Update the Janus server before backing up.".into());
	}
	Ok((route, format == offer(true)))
}
