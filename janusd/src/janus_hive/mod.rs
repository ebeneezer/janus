// SPDX-License-Identifier: GPL-3.0-or-later
//! Client state is served by authenticated peers. Browsers never select a device ID.
pub(crate) mod admit;
mod api;
mod backend;
mod broker;
mod browse;
pub(crate) mod browser;
use browser::Prompt;
mod changes;
mod definitions;
mod directory;
mod discovery;
pub(crate) mod expiry;
mod forms;
pub(crate) mod invite;
mod join;
pub(crate) mod maintenance;
mod members;
pub(crate) use members::client_pins;
mod mutate;
pub(crate) mod notice;
mod options;
mod pending;
pub(crate) use pending::recover;
mod pg_preferences;
mod portable;
mod preferences;
mod session;
pub(crate) use portable::{STATE_DDL, portable_idle};
mod replication;
mod routes;
mod run;
/// Leave room for progress and scheduling in every bounded task header.
pub(crate) const CHANGE_BYTES: usize = 30_000;
mod server;
mod subscription;
#[cfg(target_os = "android")]
pub(crate) use subscription::network::reconnect;
mod toggle;
mod wire;

use crate::janus_catalog::transport::Remote;
use axum::{Json, Router, extract::State, http::StatusCode as Code};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
pub(crate) use wire::Call;
use wire::{Layout, Row};
type Result<T> = std::result::Result<T, crate::BoxError>;
pub(crate) use routes::client;
pub(crate) use server::attach;

mod availability;
mod feed;
mod links;
mod metrics;
mod wire_stream;
pub(crate) use links::Hub;
/// Whether any saved task on this server still references the repository.
pub(crate) async fn referenced(cfg: &crate::configuration::Server, name: &str) -> Result<bool> {
	if cfg.database.portable() {
		return portable::referenced(cfg, name).await;
	}
	let db = backend::Backend::new(cfg)?.postgres().await?;
	Ok(db
		.query_one(
			"SELECT EXISTS(SELECT 1 FROM hive.definition WHERE server=$1 AND
 (body->'action'->>'repo'=$2 OR EXISTS
 (SELECT 1 FROM jsonb_array_elements(body->'action'->'items') i WHERE i->>'repo'=$2)))",
			&[&cfg.name, &name],
		)
		.await?
		.get(0))
}
