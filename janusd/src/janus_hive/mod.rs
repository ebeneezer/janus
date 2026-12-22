// SPDX-License-Identifier: GPL-3.0-or-later
//! Client state is served by authenticated peers. Browsers never select a device ID.
mod api;
mod backend;
mod browse;
mod changes;
mod definitions;
mod forms;
mod mutate;
mod options;
mod preferences;
mod replication;
mod routes;
mod run;
mod server;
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

type InitialLayout = Arc<std::sync::Mutex<Option<(std::time::Instant, Option<Layout>)>>>;
#[derive(Clone)]
pub(crate) struct Hub {
	pub(crate) links: Arc<BTreeMap<String, Remote>>,
	primary: String,
	first: InitialLayout,
}

pub(crate) async fn referenced(host: &str, name: &str) -> Result<bool> {
	let db = backend::Backend::new(host.to_owned())?.open().await?;
	Ok(db
		.query_one(
			"SELECT EXISTS(SELECT 1 FROM hive.definition WHERE server=$1 AND
 (body->'action'->>'repo'=$2 OR EXISTS
 (SELECT 1 FROM jsonb_array_elements(body->'action'->'items') i WHERE i->>'repo'=$2)))",
			&[&host, &name],
		)
		.await?
		.get(0))
}
