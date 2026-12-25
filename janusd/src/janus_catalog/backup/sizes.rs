// SPDX-License-Identifier: GPL-3.0-or-later
//! Look up selected paths only in this client's published repository.
use super::super::{generation, portable};
use super::{Code, Config, Counter, Json, State};
use axum::extract::ConnectInfo;
use std::{collections::BTreeMap, time::Duration};
use tokio_postgres::NoTls;

type Sizes = BTreeMap<String, u64>;
pub(super) async fn read(
	State((devices, _, cfg, _)): State<Config>,
	ConnectInfo(peer): ConnectInfo<Counter>,
	Json((repo, paths)): Json<(String, Vec<String>)>,
) -> Result<Json<Sizes>, Code> {
	let (name, _) = devices.iter().find(|(_, d)| d.id == peer.1).ok_or(Code::FORBIDDEN)?;
	if !cfg.repositories.contains_key(&repo)
		|| paths.len() > 4096
		|| paths.iter().any(|p| p.len() > 4096 || p.contains('\0'))
	{
		return Err(Code::BAD_REQUEST);
	}
	let lookup = async {
		if cfg.database.portable() {
			return portable::sizes(&cfg.database, &repo, name, &paths).await;
		}
		let (db, conn) = generation::reader(&cfg)?.connect(NoTls).await?;
		tokio::spawn(async move {
			let _ = conn.await;
		});
		let rows = db.query(include_str!("sizes.sql"), &[&repo, name, &paths]).await?;
		let mut sizes = Sizes::new();
		for r in rows {
			if let Some(n) = r.try_get::<_, Option<i64>>(1)? {
				sizes.insert(r.try_get(0)?, n.try_into()?);
			}
		}
		Ok(sizes)
	};
	tokio::time::timeout(Duration::from_secs(4), lookup)
		.await
		.map_err(|_| Code::GATEWAY_TIMEOUT)?
		.map(Json)
		.map_err(|_| Code::SERVICE_UNAVAILABLE)
}
