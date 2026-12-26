// SPDX-License-Identifier: GPL-3.0-or-later
//! Start the mobile client with only the platform-specific routes supplied by the shell.
use crate::{BoxError, Telemetry, janus_client::file, janus_hive, session};
use axum::{Router, body::Bytes};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use std::path::PathBuf;
use tokio::net::TcpListener;

pub(crate) async fn start(path: PathBuf, attach: impl FnOnce(Router) -> Router) -> Result<(String, String), BoxError> {
	if file::CONFIG.get_or_init(|| path.clone()) != &path {
		return Err("private directory changed".into());
	}
	let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
	let host = listener.local_addr()?.to_string();
	let mut random = [0u8; 32];
	aws_lc_rs::rand::fill(&mut random).map_err(|_| "random source unavailable")?;
	let token = URL_SAFE_NO_PAD.encode(random);
	let stats = Telemetry::new(true);
	let client = janus_hive::client(stats.clone(), file::load()?).await?;
	let web = janusd::janus_http::web::mount(
		stats.attach(client),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/index"))),
		Bytes::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/icon"))),
	);
	let web = session::protect(attach(web), host.clone(), token.clone());
	tokio::spawn(async move {
		if axum::serve(listener, web).await.is_err() {
			eprintln!("Local UI stopped");
		}
	});
	Ok((host, token))
}
