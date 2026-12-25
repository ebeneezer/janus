// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared, parameterized catalog and state access for SQLite, MariaDB and MySQL.
use super::{Database, Result};
use crate::configuration::Backend;
use sqlx::{AnyConnection as Db, ConnectOptions, Connection, any::AnyConnectOptions, query, query_scalar};
mod catalog;
mod innodb;
mod lease;
pub(crate) use lease::Lease;
mod project;
mod schema;
mod sqlite;
pub(crate) use project::project;
pub(crate) enum Area {
	Catalog,
	State,
}

pub(super) async fn prepare(d: &Database) -> Result<()> {
	sqlx::any::install_default_drivers();
	if d.sqlite() {
		sqlite::prepare(d).await
	} else {
		innodb::prepare(d).await
	}
}

pub(crate) async fn open(d: &Database, area: Area) -> Result<Lease> {
	sqlx::any::install_default_drivers();
	if d.sqlite() {
		return sqlite::open(d, false).await.map(Lease::new);
	}
	let name = match area {
		Area::Catalog => &d.catalog,
		Area::State => &d.state,
	};
	innodb::connect(d, name).await
}

/// Keep byte strings distinct, including backslashes and invalid UTF-8.
pub(crate) fn display(raw: &[u8]) -> String {
	if let Ok(text) = std::str::from_utf8(raw)
		&& !text.contains('\0')
	{
		return text.replace('\\', "\\\\");
	}
	use std::fmt::Write;
	let mut out = String::new();
	for &b in raw {
		match b {
			b'\\' => out.push_str("\\\\"),
			1..=127 => out.push(b as char),
			_ => write!(out, "\\{b:03o}").expect("string"),
		}
	}
	out
}
