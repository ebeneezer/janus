// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn add(State(h): State<Hub>, Query(size): Query<frame::Size>, req: Request) -> Result<Code, Code> {
	if h.names().is_empty() {
		return Err(Code::CONFLICT);
	}
	let key = frame::decode(size, req).await?;
	admit::expand::server(h, key).await
}
