// SPDX-License-Identifier: GPL-3.0-or-later
//! An unpaired browser can redeem only the local installer's existing one-use grant.
use super::{Link, Sessions, cookie, derive, file};
use crate::janus_hive::{Hub, admit};
use axum::{
	Extension,
	extract::State,
	http::{StatusCode as Code, header},
	response::{IntoResponse, Response},
};
use std::{
	sync::Arc,
	time::{Duration, Instant},
};
pub(super) const PATH: &str = "/api/client/setup";
pub(super) type Slot = Arc<tokio::sync::Mutex<Option<Grant>>>;
pub(super) struct Grant {
	pub token: String,
	pub ticket: String,
	pub expiry: Instant,
	pub scope: Option<String>,
}
mod redeem;
pub(super) use redeem::open;

impl Sessions {
	pub(super) fn activate(&self) -> Result<(), Code> {
		let cfg = file::load().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		let key = cfg.identity.get("key.pem").ok_or(Code::SERVICE_UNAVAILABLE)?;
		let mut ticket = self.ticket.lock().map_err(|_| Code::SERVICE_UNAVAILABLE)?;
		*ticket = None;
		*self.key.write().map_err(|_| Code::SERVICE_UNAVAILABLE)? = derive(key.as_bytes());
		Ok(())
	}
}

// Discard unused secrets even when no browser ever opens the link.
pub(super) fn expire(slot: Slot) {
	tokio::spawn(async move {
		tokio::time::sleep(Duration::from_secs(601)).await;
		let mut lock = slot.lock().await;
		if lock.as_ref().is_some_and(|g| g.expiry <= Instant::now()) {
			*lock = None;
		}
	});
}
