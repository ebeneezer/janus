// SPDX-License-Identifier: GPL-3.0-or-later
//! Server admission uses the existing invitation socket, never the anonymous HTTP service.
use super::*;
use crate::{
	configuration::Server,
	janus_catalog::{devices::Counter, transport::Remote},
	janus_client::file::Identity,
	janus_hive::invite::{self, Ticket},
	janus_host::save::WRITER,
};
use axum::{
	Json, Router,
	extract::{ConnectInfo, DefaultBodyLimit},
	http::StatusCode as Code,
	routing::post,
};
use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	net::TcpStream,
	time::{Duration, timeout},
};
mod config;
mod inbound;
mod outbound;
mod pending;
mod wire;
pub(crate) use inbound::receive;
pub(crate) use pending::resume;

const PATH: &str = "/api/hive/pair";
pub(crate) fn attach(app: Router) -> Router {
	app.route(
		PATH,
		post(add).get(pending::receipt).layer(DefaultBodyLimit::max(16384)),
	)
}
async fn add(ConnectInfo(actor): ConnectInfo<Counter>, Json(key): Json<String>) -> Code {
	if actor.2 {
		return Code::FORBIDDEN;
	}
	let Ok(ticket) = Ticket::parse(&key) else {
		return Code::BAD_REQUEST;
	};
	static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
	let Ok(slot) = BUSY.try_lock() else {
		return Code::TOO_MANY_REQUESTS;
	};
	tokio::spawn(async move {
		let result = outbound::start(actor.1, ticket).await;
		drop(slot);
		result
	})
	.await
	.unwrap_or(Code::SERVICE_UNAVAILABLE)
}
fn authorize(c: &Server, actor: &str) -> Result<()> {
	if !devices::load(c, None)?.values().any(|d| !d.replica && d.id == actor) {
		return Err("inactive member".into());
	}
	Ok(())
}
