// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use aws_lc_rs::constant_time::verify_slices_are_equal;

pub(in super::super) async fn open(
	State(h): State<Hub>,
	Extension(auth): Extension<Sessions>,
	Extension(link): Extension<Link>,
	Extension(scope): Extension<String>,
	token: String,
) -> Result<Response, Code> {
	let mut slot = auth.setup.try_lock().map_err(|_| Code::TOO_MANY_REQUESTS)?;
	let g = slot.as_mut().ok_or(Code::GONE)?;
	if g.expiry <= Instant::now() {
		*slot = None;
		return Err(Code::GONE);
	}
	if verify_slices_are_equal(g.token.as_bytes(), token.as_bytes()).is_err()
		|| g.scope.as_ref().is_some_and(|s| s != &scope)
	{
		return Err(Code::GONE);
	}
	if !h.names().is_empty() {
		*slot = None;
		return Err(Code::CONFLICT);
	}
	g.scope = Some(scope.clone());
	let left = g
		.expiry
		.saturating_duration_since(Instant::now())
		.min(Duration::from_secs(15));
	tokio::time::timeout(left, admit::install(h, g.ticket.clone()))
		.await
		.map_err(|_| Code::SERVICE_UNAVAILABLE)?
		.map_err(|_| Code::SERVICE_UNAVAILABLE)?;
	let timely = g.expiry > Instant::now();
	*slot = None;
	auth.activate()?;
	auth.prior.cancel();
	if !timely {
		return Err(Code::GONE);
	}
	auth.paired(None)?;
	let cookie = auth.cookie(&scope, link.local.port(), cookie::now());
	Ok((Code::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}
