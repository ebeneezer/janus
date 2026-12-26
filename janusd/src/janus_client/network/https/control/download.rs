// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn get_root(State(c): State<Control>) -> impl axum::response::IntoResponse {
	let live = c.live.borrow();
	let data = live
		.as_ref()
		.and_then(Endpoint::download)
		.ok_or(StatusCode::NOT_FOUND)?;
	Ok::<_, StatusCode>((
		[
			("Content-Type", "application/pkix-cert"),
			("Content-Disposition", "attachment; filename=\"Janus-CA.cer\""),
			("Cache-Control", "no-store"),
		],
		data,
	))
}
