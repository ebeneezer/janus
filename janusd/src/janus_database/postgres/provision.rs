// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Client, Database, Result, open, schema, verify};
pub(super) struct Plan<'a> {
	name: &'a str,
	existing: Option<Client>,
}
pub(super) async fn plan<'a>(db: &Client, d: &Database, name: &'a str) -> Result<Plan<'a>> {
	let row=db.query_opt("SELECT datdba=current_user::regrole AND NOT datistemplate AND datallowconn AND pg_encoding_to_char(encoding)='UTF8' FROM pg_database WHERE datname=$1",&[&name]).await?;
	let existing = if let Some(row) = row {
		if !row.get::<_, bool>(0) {
			return Err("Database name unavailable or owned by another login.".into());
		}
		let client = open(d, name).await?;
		verify::inspect(&client, d, name).await?;
		Some(client)
	} else {
		None
	};
	Ok(Plan { name, existing })
}
impl Plan<'_> {
	pub(super) async fn apply(self, db: &Client, d: &Database) -> Result<()> {
		let name = self.name;
		let mut client = if let Some(conn) = self.existing {
			conn
		} else {
			let quoted: String = db.query_one("SELECT quote_ident($1)", &[&name]).await?.get(0);
			db.batch_execute(&format!("CREATE DATABASE {quoted} TEMPLATE template0 ENCODING 'UTF8'"))
				.await?;
			db.batch_execute(&format!("REVOKE ALL ON DATABASE {quoted} FROM PUBLIC"))
				.await?;
			open(d, name).await?
		};
		if verify::inspect(&client, d, name).await? {
			let tx = client.transaction().await?;
			tx.batch_execute("REVOKE CREATE ON SCHEMA public FROM PUBLIC").await?;
			if name == d.catalog {
				tx.batch_execute(&schema::catalog()).await?;
			}
			if name == d.state {
				tx.batch_execute(&schema::state()).await?;
			}
			if verify::inspect(&tx, d, name).await? {
				return Err("Database setup failed.".into());
			}
			tx.commit().await?;
		}
		Ok(())
	}
}
