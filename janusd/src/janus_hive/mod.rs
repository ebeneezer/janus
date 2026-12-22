// SPDX-License-Identifier: GPL-3.0-or-later
//! Client state is served by authenticated peers. Browsers never select a device ID.
mod api;
mod backend;
mod browse;
mod definitions;
mod forms;
mod options;
mod preferences;
mod replication;
mod routes;
mod server;
mod wire;

use crate::janus_catalog::transport::Remote;
use axum::{Json, Router, extract::State, http::StatusCode as Code};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
use wire::{Call, Layout, Row};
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
