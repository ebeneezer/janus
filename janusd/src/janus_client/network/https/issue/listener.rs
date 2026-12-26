// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Result};
use hyper::{Method, Request, Response, StatusCode, server::conn::http1, service::service_fn};
use hyper_util::rt::TokioIo;
use tokio::{net::TcpListener, task::JoinSet, time::timeout};
mod bind;

/// Dropping the owner aborts the listener and every open connection.
pub(super) async fn serve(token: &str, value: &str) -> Result<JoinSet<()>> {
	let listener = bind::port80().await?;
	start(listener, token, value)
}

fn start(listener: TcpListener, token: &str, value: &str) -> Result<JoinSet<()>> {
	if token.is_empty()
		|| !token
			.bytes()
			.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
	{
		return Err("invalid HTTP-01 token".into());
	}
	let path = format!("/.well-known/acme-challenge/{token}");
	let answer = value.to_owned();
	let mut server = JoinSet::new();
	server.spawn(async move {
		let mut sockets = JoinSet::new();
		loop {
			tokio::select! {
				_ = sockets.join_next(), if !sockets.is_empty() => continue,
				stream = listener.accept(), if sockets.len() < 64 => {
					let Ok((io,_)) = stream else { break };
					let path = path.clone();
					let answer = answer.clone();
					sockets.spawn(async move {
						let svc = service_fn(move |req: Request<_>| {
							let mut out = Response::new(String::new());
							if req.method() == Method::GET && req.uri() == path.as_str() {
								*out.body_mut() = answer.clone();
								out.headers_mut().insert("Content-Type", hyper::header::HeaderValue::from_static("application/octet-stream"));
							} else {
								*out.status_mut() = StatusCode::NOT_FOUND;
							}
							std::future::ready(Ok::<_,std::convert::Infallible>(out))
						});
						let conn = http1::Builder::new().keep_alive(false).serve_connection(TokioIo::new(io), svc);
						let _ = timeout(Duration::from_secs(5), conn).await;
					});
				}
			}
		}
	});
	Ok(server)
}

#[cfg(test)]
mod tests;
