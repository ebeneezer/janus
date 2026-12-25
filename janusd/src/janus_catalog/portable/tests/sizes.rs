// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use crate::configuration::Server;

pub(super) async fn check(cfg: &Server) -> Result<()> {
	let paths = ["dir", "dir/extra", "DIR", "absent", ""].map(String::from);
	let sizes = |repo, host| super::super::sizes(&cfg.database, repo, host, &paths);
	let values = sizes("test", "sample").await?;
	assert_eq!(values.len(), 3);
	assert_eq!(values["dir"], 85);
	assert_eq!(values["dir/extra"], 43);
	assert_eq!(values[""], 85);
	assert!(sizes("other", "sample").await?.is_empty());
	assert!(sizes("test", "different").await?.is_empty());
	Ok(())
}
