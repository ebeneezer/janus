// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Result, Row};
use std::time::Duration;
use tokio_postgres::{Client, Config, NoTls};

pub(super) struct Backend {
	pub name: String,
	config: Config,
	pub reader: Config,
	pub permits: tokio::sync::Semaphore,
}

impl Backend {
	pub fn new(cfg: &crate::configuration::Server) -> Result<Self> {
		let mut config = cfg.database.connection(&cfg.database.state)?;
		config
			.application_name("janusd-state")
			.connect_timeout(Duration::from_secs(3));
		Ok(Self {
			name: cfg.name.clone(),
			reader: crate::janus_catalog::generation::reader(cfg)?,
			config,
			permits: tokio::sync::Semaphore::new(5),
		})
	}
	pub async fn open(&self) -> Result<Client> {
		let (db, conn) = self.config.connect(NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		Ok(db)
	}
}

pub(super) fn decode(r: &tokio_postgres::Row) -> Result<Row> {
	Ok(Row {
		device: r.try_get(0)?,
		revision: r.try_get(1)?,
		issuer: r.try_get(2)?,
		layout: serde_json::from_value(r.try_get(3)?)?,
	})
}
pub(super) async fn merge(db: &Client, row: &Row) -> Result<()> {
	if row.revision < 1 || row.device.len() != 64 || !row.layout.valid() {
		return Err("invalid peer record".into());
	}
	db.execute(
		"INSERT INTO hive.preference AS p(device,revision,issuer,layout) VALUES ($1,$2,$3,$4)
 ON CONFLICT(device) DO UPDATE SET revision=$2,issuer=$3,layout=$4
 WHERE (p.revision,p.issuer COLLATE \"C\") < ($2,$3::text COLLATE \"C\")",
		&[
			&row.device,
			&row.revision,
			&row.issuer,
			&serde_json::to_value(&row.layout)?,
		],
	)
	.await?;
	Ok(())
}
