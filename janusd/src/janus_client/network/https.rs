// SPDX-License-Identifier: GPL-3.0-or-later
//! Only the browser listener uses this identity. Never share the Hive mTLS key.
use super::{BoxError, SocketAddr, file};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio_rustls::{
	TlsAcceptor,
	rustls::{ServerConfig, crypto::aws_lc_rs::default_provider, pki_types::ServerName},
};
pub(crate) mod acme;
mod certificate;
mod control;
mod identity;
mod issue;
pub(crate) mod policy;
mod tailscale;
use policy::{Mode, Settings};
mod rotate;
mod validate;
pub(super) use rotate::serve;
pub(super) type Live = tokio::sync::watch::Receiver<Option<Endpoint>>;
pub(super) type Result<T> = std::result::Result<T, BoxError>;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Certificate {
	pub name: String,
	#[serde(default)]
	local: bool,
	pub chain: String,
	pub key: String,
}
#[derive(Clone)]
pub(super) struct Endpoint {
	pub name: Arc<str>,
	pub accept: TlsAcceptor,
	pub until: i64,
	pub public: Arc<str>,
	pub temporary: bool,
	pub root: Option<Arc<str>>,
}
