// SPDX-License-Identifier: GPL-3.0-or-later
//! Hyper sends 100 Continue when the server first polls the body, after admission.
use super::{Arc, Meter, Relaxed, Result};
use axum::body::Body;
use hyper::{Request, Response, StatusCode, body::Incoming};
use tokio::{io::DuplexStream, sync::Notify, time::Duration};
use tokio_util::io::ReaderStream;

fn request(target: &str, probe: bool, ready: Arc<Notify>) -> Result<(Request<Body>, DuplexStream)> {
	let (reader, writer) = tokio::io::duplex(524288);
	let body = Body::from_stream(ReaderStream::with_capacity(reader, 131072));
	let mut req = Request::post(target)
		.header("Content-Type", "application/octet-stream")
		.header("Expect", "100-continue");
	if probe {
		req = req.header("Prefer", "wait=0");
	}
	let mut req = req.body(body)?;
	hyper::ext::on_informational(&mut req, move |r| {
		if r.status() == StatusCode::CONTINUE {
			ready.notify_one();
		}
	});
	Ok((req, writer))
}

/// Queue once on contention. Never retry after releasing the writer to the packer.
pub(super) async fn open<F: Future<Output = Result<Response<Incoming>>>>(
	send: impl Fn(Request<Body>) -> F,
	target: &str,
	m: &Meter,
) -> Result<(DuplexStream, std::pin::Pin<Box<F>>)> {
	let mut probe = true;
	loop {
		m.check()?;
		let ready = Arc::new(Notify::new());
		let (req, writer) = request(target, probe, ready.clone())?;
		let mut response = Box::pin(send(req));
		loop {
			tokio::select! {
				_ = ready.notified() => {
					m.check()?;
					return Ok((writer, response));
				}
				result = &mut response => {
					if probe && result?.status() == StatusCode::LOCKED {
						m.waiting_for_repo.store(true, Relaxed);
						probe = false;
						break;
					}
					return Err("Backup destination unavailable.".into());
				}
				_ = tokio::time::sleep(Duration::from_millis(120)) => m.check()?,
			}
		}
	}
}

#[cfg(test)]
mod tests;
