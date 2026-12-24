// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use http_body_util::BodyExt;
use hyper::{client, server, service::service_fn};
use hyper_util::rt::TokioIo;

async fn exchange(mut req: Request<Body>) -> Result<Response<Incoming>> {
	let (a, b) = tokio::io::duplex(4096);
	let service = service_fn(|req: Request<Incoming>| async move {
		let mut res = Response::new(Body::empty());
		if req.headers().contains_key("Prefer") {
			*res.status_mut() = StatusCode::LOCKED;
		} else {
			req.into_body().collect().await?;
		}
		Ok::<_, hyper::Error>(res)
	});
	tokio::spawn(async move {
		let _ = server::conn::http1::Builder::new()
			.serve_connection(TokioIo::new(a), service)
			.await;
	});
	let (mut sender, conn) = client::conn::http1::handshake(TokioIo::new(b)).await?;
	tokio::spawn(conn);
	req.headers_mut().insert("Connection", "close".parse()?);
	Ok(sender.send_request(req).await?)
}

#[tokio::test]
async fn upload_waits_for_continue() {
	let m = Meter::default();
	let send = |req: Request<Body>| {
		assert_eq!(m.sample()["waiting_for_repo"], !req.headers().contains_key("Prefer"));
		assert_eq!(m.sample()["bytes"], 0);
		exchange(req)
	};
	let (writer, response) = tokio::time::timeout(Duration::from_secs(2), open(send, "/", &m))
		.await
		.unwrap()
		.unwrap();
	drop(writer);
	assert_eq!(response.await.unwrap().status(), StatusCode::OK);
}

#[tokio::test]
async fn stop_while_queued() {
	let m = Meter::default();
	let send = |req: Request<Body>| async {
		if req.headers().contains_key("Prefer") {
			return exchange(req).await;
		}
		assert_eq!(m.sample()["waiting_for_repo"], true);
		m.stop.store(true, Relaxed);
		std::future::pending().await
	};
	assert!(
		tokio::time::timeout(Duration::from_secs(2), open(send, "/", &m))
			.await
			.unwrap()
			.is_err()
	);
	assert_eq!(m.sample()["stopping"], true);
}
