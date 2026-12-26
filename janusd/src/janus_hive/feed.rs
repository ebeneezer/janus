// SPDX-License-Identifier: GPL-3.0-or-later
//! Push the current state immediately. A membership change requires fresh mTLS.
use super::Router;
mod checks;
mod stream;
use crate::configuration::Server;
use axum::{body::Body, routing::get};
use checks::Checks;
pub(super) use checks::Report;
use std::sync::LazyLock;
pub(crate) use stream::attach;
use tokio::{
	sync::watch,
	time::{Duration, timeout},
};

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Frame {
	pub name: String,
	pub series: Option<String>,
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub browsers: Vec<super::Prompt>,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub exclusions: Option<Report>,
	#[serde(skip)]
	checks: Checks,
	#[serde(skip)]
	epoch: u64,
}
static LIVE: LazyLock<watch::Sender<Frame>> = LazyLock::new(|| watch::Sender::new(Frame::default()));

pub(super) fn publish(c: &Server, renew: bool, reset: bool) {
	LIVE.send_if_modified(|f| {
		if !renew && f.series == c.borg_version {
			return false;
		}
		f.epoch += u64::from(renew);
		if reset {
			f.checks = Checks::new(c);
			f.exclusions = f.checks.report();
		}
		f.name.clone_from(&c.name);
		f.series.clone_from(&c.borg_version);
		true
	});
}
pub(super) fn browsers(list: Vec<super::Prompt>) {
	LIVE.send_if_modified(|f| {
		if f.browsers == list {
			return false;
		}
		f.browsers = list;
		true
	});
}
pub(super) fn epoch() -> u64 {
	LIVE.borrow().epoch
}

/// A request sent before the current membership change cannot acknowledge it.
pub(super) fn observe(epoch: u64, name: &str, list: Option<&std::collections::BTreeSet<String>>) {
	LIVE.send_if_modified(|f| {
		if epoch != f.epoch || !f.checks.observe(name, list.unwrap_or(&Default::default())) {
			return false;
		}
		f.exclusions = f.checks.report();
		true
	});
}
