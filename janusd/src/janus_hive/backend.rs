// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, session::Session};
use crate::{
	configuration::{Database, Server},
	janus_catalog::generation::{self, Versions},
};
use std::time::Duration;
use tokio_postgres::{Client, Config, NoTls};

enum Driver {
	Postgres(Box<(Config, Config)>),
	Portable(Database),
}

/// Per-server settings and concurrency limit for administrative requests.
pub(super) struct Backend {
	pub name: String,
	driver: Driver,
	pub permits: tokio::sync::Semaphore,
}

impl Backend {
	/// Keep only the selected backend's connection settings.
	pub fn new(cfg: &Server) -> Result<Self> {
		let driver = if cfg.database.portable() {
			Driver::Portable(cfg.database.clone())
		} else {
			let mut config = cfg.database.connection(&cfg.database.state)?;
			config
				.application_name("janusd-state")
				.connect_timeout(Duration::from_secs(3));
			Driver::Postgres(Box::new((config, generation::reader(cfg)?)))
		};
		Ok(Self {
			name: cfg.name.clone(),
			driver,
			permits: tokio::sync::Semaphore::new(5),
		})
	}

	/// Open a PostgreSQL state connection.
	pub async fn postgres(&self) -> Result<Client> {
		let Driver::Postgres(pair) = &self.driver else {
			return Err("expected PostgreSQL".into());
		};
		let (db, conn) = pair.0.connect(NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		Ok(db)
	}

	/// Open the configured state store.
	pub async fn open(&self) -> Result<Session> {
		match &self.driver {
			Driver::Portable(db) => Ok(Session::Portable(super::portable::state(db).await?)),
			Driver::Postgres(_) => Ok(Session::Postgres(self.postgres().await?)),
		}
	}

	/// Resolve draft pins against the same backend as the state store.
	pub async fn versions(&self) -> Result<Versions> {
		match &self.driver {
			Driver::Portable(db) => generation::portable(db).await,
			Driver::Postgres(pair) => generation::current(&pair.1).await,
		}
	}
}
