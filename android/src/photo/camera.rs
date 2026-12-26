// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::atomic::{AtomicU16, Ordering};

struct Request(i32);
impl Drop for Request {
	fn drop(&mut self) {
		callback::finish(self.0, Ok(false));
	}
}

pub(super) async fn capture(app: &AndroidApp) -> Reply {
	static NEXT: AtomicU16 = AtomicU16::new(1);
	let id = i32::from(NEXT.fetch_add(1, Ordering::Relaxed));
	let request = Request(id);
	let dir = app.internal_data_path().ok_or("Missing private directory.")?;
	let file = tempfile::tempfile_in(dir).map_err(|_| "No private camera buffer.")?;
	let (tx, rx) = oneshot::channel();
	crate::window::post(app, move |e, owner| {
		let uri = match intent::prepare(e, owner) {
			Ok(uri) => uri,
			Err(_) => {
				e.exception_clear();
				let _ = tx.send(Err("Could not prepare the camera."));
				return Ok(());
			}
		};
		let mut active = callback::ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
		if tx.is_closed() || active.is_some() {
			return Ok(());
		}
		*active = Some(callback::Target {
			id,
			tx,
			file,
			uri: e.new_global_ref(&uri)?,
		});
		drop(active);
		if intent::launch(e, owner, &uri, id).is_err() {
			e.exception_clear();
			callback::finish(id, Err("Cannot open the system camera."));
		}
		Ok(())
	});
	let answer = tokio::time::timeout(Duration::from_secs(300), rx)
		.await
		.map_err(|_| "Camera timed out.")?
		.map_err(|_| "Camera interrupted.")?;
	drop(request);
	answer
}
