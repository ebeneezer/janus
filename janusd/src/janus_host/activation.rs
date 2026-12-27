// SPDX-License-Identifier: GPL-3.0-or-later
use super::{ACTIVE, Result, Server};
use crate::janus_hive::{invite, notice};

/// Invalidate before waking writers. Replicated and local removals use this same transition.
pub(crate) fn activated(c: &Server) {
	let mut old = None;
	ACTIVE.send_modify(|current| {
		old = current.replace(c.clone());
		if old.as_ref() != Some(c) {
			let vacant = c.clients.is_empty() && c.replicas.is_empty();
			invite::invalidate(vacant || old.as_ref().is_some_and(|o| o.revoked != c.revoked));
		}
	});
	notice::activated(c, old.as_ref());
}

/// Prevent an in-flight issuer from publishing a stale ticket after a revocation.
pub(crate) fn publish_invitation(c: &Server, publish: impl FnOnce()) -> Result<()> {
	let active = ACTIVE.borrow();
	if active.as_ref() != Some(c) {
		return Err("Server settings changed during invitation");
	}
	publish();
	Ok(())
}
