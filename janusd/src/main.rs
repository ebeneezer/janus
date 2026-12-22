// SPDX-License-Identifier: GPL-3.0-or-later

//! janusd binary entry point: HTTP/REST server over the KV store.

mod args;
mod janus_definition;
mod janus_hive;
mod janus_paths;
mod janus_release;
mod profile;

mod configuration;
mod cpu;
mod janus_catalog;
use axum::{Json, Router, routing::get};
use std::process::ExitCode;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// Boxed error for the top-level [`run`] function.
type BoxError = Box<dyn std::error::Error + Send + Sync>;

#[tokio::main]
async fn main() -> ExitCode {
	match run().await {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			tracing::error!("startup failed: {err}");
			ExitCode::FAILURE
		}
	}
}

/// Starts the HTTP server; returns on shutdown or error.
async fn run() -> Result<(), BoxError> {
	tracing_subscriber::fmt()
		.with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
		.init();

	let args = match args::parse() {
		Ok(args) => args,
		Err(msg) if msg == args::HELP_REQUESTED => {
			print!("{}", args::help());
			return Ok(());
		}
		Err(msg) => return Err(msg.into()),
	};

	let cfg = if args.client {
		configuration::Server::default()
	} else {
		configuration::Server::load()?
	};
	let bind = args
		.bind
		.or(cfg.bind.clone())
		.unwrap_or_else(|| args::DEFAULT_BIND.into());
	let secure = !cfg.clients.is_empty() || !cfg.replicas.is_empty();
	let app = if args.client {
		janus_hive::client().await?
	} else {
		Router::new().route("/api/health", get(async || Json(serde_json::json!({"status":"ok"}))))
	};
	let devices = janus_catalog::devices::load(&cfg)?;
	let app = if secure {
		janus_catalog::api(app, &cfg, devices.clone())?
	} else {
		app
	};
	let app = profile::configure(app, args.client, secure).await?;
	let listener = TcpListener::bind(bind).await?;
	if secure {
		return janus_catalog::serve(listener, app, devices).await;
	}
	axum::serve(listener, app).await?;
	Ok(())
}
