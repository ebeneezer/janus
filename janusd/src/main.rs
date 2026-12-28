// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared binary. The start mode selects the TOML schema.
mod args;
mod configuration;
mod cpu;
mod janus_activity;
mod janus_catalog;
mod janus_client;
mod janus_database;
mod janus_definition;
mod janus_hive;
mod janus_host;
mod janus_index;
mod janus_log;
mod janus_paths;
mod janus_release;
mod janus_runner;
mod janus_runtime;
mod journal;
mod profile;
mod start;
use janusd::janus_telemetry::Telemetry;
use std::process::ExitCode;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

fn main() -> ExitCode {
	match start::launch() {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			tracing::error!("startup failed: {err}");
			ExitCode::FAILURE
		}
	}
}

#[tokio::main]
async fn run() -> Result<(), BoxError> {
	let log = janus_log::Log::start();
	#[cfg(target_os = "linux")]
	if std::env::args().nth(1).as_deref() == Some("--create-hive") {
		return janus_runtime::create(log).await;
	}
	#[cfg(target_os = "linux")]
	if let Some(result) = janus_client::command().await {
		return result;
	}
	if let Some(result) = janus_host::pairing::command().await {
		return result;
	}
	if std::env::args().skip(1).eq(["--trash"]) {
		configuration::borg::detect(None).await;
		return janus_host::process().await.map_err(Into::into);
	}
	if std::env::args().len() == 2
		&& let Some(op) = std::env::args().nth(1)
		&& matches!(op.as_str(), "--check-prune" | "--prune")
	{
		configuration::borg::detect(None).await;
		return janus_host::prune(op == "--check-prune").await.map_err(Into::into);
	}
	let args = match args::parse() {
		Ok(args) => args,
		Err(msg) if msg == args::HELP_REQUESTED => {
			print!("{}", args::help());
			return Ok(());
		}
		Err(msg) => return Err(msg.into()),
	};
	let stats = Telemetry::new(args.client);
	if !args.client {
		return janus_runtime::run(args.bind, stats, log).await;
	}
	janus_client::serve(args.bind, stats).await
}
