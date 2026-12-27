// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn join(auth: Sessions, h: Hub, invite: &str) -> Result<String, BoxError> {
	let mut slot = auth.setup.try_lock().map_err(|_| "setup busy")?;
	admit::install(h, invite.to_owned()).await?;
	*slot = None;
	auth.activate().map_err(|_| "activation failed")?;
	auth.prior.cancel();
	Ok("Enrolled".into())
}
pub(super) fn prepare(auth: Sessions, arg: &str) -> Result<String, BoxError> {
	admit::validate(arg)?;
	let token = revision()?;
	setup::expire(auth.setup.clone());
	let mut slot = auth.setup.try_lock().map_err(|_| "busy")?;
	*slot = Some(setup::Grant {
		token: token.clone(),
		ticket: arg.to_owned(),
		expiry: Instant::now() + Duration::from_secs(600),
		scope: None,
	});
	Ok(token)
}
