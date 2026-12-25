// SPDX-License-Identifier: GPL-3.0-or-later

mod archive;
pub(crate) mod backup;
mod client;
mod criteria;
mod database;
pub(crate) mod devices;
mod dial;
mod export;
pub(crate) mod generation;
mod identities;
mod inventory;
pub(crate) mod listener;
mod page;
mod pipe;
mod plan;
mod plan_rows;
mod portable;
mod query;
pub(crate) mod secret;
mod server;
mod statements;
pub(crate) mod tls;
pub(crate) mod transport;

use serde::{Deserialize, Serialize};

type Error = super::BoxError;
type Result<T> = std::result::Result<T, Error>;
pub(crate) use client::attach;
pub(crate) use server::api;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
enum View {
	Archives,
	Directory,
	History,
	Search,
	Repositories,
	Clients,
	Status,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Request {
	server: String,
	#[serde(default)]
	repo: String,
	view: View,
	#[serde(default)]
	origin: i32,
	#[serde(default)]
	path: String,
	#[serde(default)]
	file: i32,
	#[serde(default)]
	filter: String,
	criteria: Option<criteria::Criteria>,
	#[serde(default)]
	offset: i64,
	#[serde(default)]
	generation: String,
}
impl Request {
	fn valid(&self) -> bool {
		janusd::janus_ident::validate_name(&self.server).is_ok()
			&& (matches!(self.view, View::Repositories | View::Clients | View::Status)
				|| janusd::janus_ident::validate_name(&self.repo).is_ok())
			&& (0..=100_000_000).contains(&self.offset)
			&& self.criteria.as_ref().is_none_or(criteria::Criteria::valid)
			&& self.filter.len() <= 256
			&& self.generation.len() <= 24
			&& self.path.len() <= 8192
			&& !self.filter.contains('\0')
			&& !self.path.contains('\0')
			&& match self.view {
				View::Repositories | View::Clients | View::Status => true,
				View::History => self.file > 0,
				View::Archives => true,
				View::Directory => self.origin >= 0,
				View::Search => self.criteria.is_some() || !self.filter.trim().is_empty(),
			}
	}
}

pub(crate) use tls::credential;
