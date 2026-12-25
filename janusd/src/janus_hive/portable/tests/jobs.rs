// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Schedule changes reset the deadline without overwriting reports.
pub(super) async fn check(c: &Server) -> Result<()> {
	use maintenance::{claim, read, save};
	assert_eq!(read(c).await?, json!({}));
	save(c, "compact", json!({"ok":true})).await?;
	assert_eq!(claim(c, "compact", 1, 10).await?, (86410, false));
	let due = || claim(c, "compact", 1, 86410);
	let (a, b) = tokio::join!(due(), due());
	assert_ne!(a?.1, b?.1);
	assert_eq!(read(c).await?["compact"], json!({"next":172810,"report":{"ok":true}}));
	assert_eq!(claim(c, "compact", 2, 86410).await?, (259210, false));
	assert_eq!(claim(c, "compact", 0, 86410).await?, (86410, false));
	assert!(read(c).await?["compact"]["next"].is_null());
	assert_eq!(claim(c, "prune", 4, 10).await?, (345610, false));
	save(c, "prune", json!({"items":4})).await?;
	assert_eq!(read(c).await?["prune"], json!({"next":345610,"report":{"items":4}}));
	Ok(())
}
