// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Reader, Result, Value, get, json};

pub(super) async fn check(db: &Reader) -> Result<Value> {
	let params = json!({"view":"search","criteria":{"name":"FILE","path":"DiR/",
		"kind":8,"min":41,"max":41,"modified":1000,"until":2000,"archive":"11".repeat(32),
		"saved":1767225600000_i64,"before":1767312000000_i64}});
	let results = get(db, params).await?;
	let file = &results["items"][0];
	assert_eq!(file["path"], r"dir/file\377");
	assert_eq!(file["count"], 2);
	assert_eq!(file["bytes"], "42");
	assert_eq!(file["latest"]["archive"], "22".repeat(32));
	let list = get(
		db,
		json!({"view":"directory","path":"dir","origin":file["origin"],"offset":1}),
	)
	.await?;
	assert_eq!(&list["items"][0], file);
	let free = get(db, json!({"view":"search","filter":"FirST"})).await?;
	assert_eq!(&free["items"][0], file);
	let arc = get(db, json!({"view":"search","criteria":{"archive":"22".repeat(32)}})).await?;
	assert_eq!(arc["items"][1]["path"], "dir/extra");
	let hit = get(db, json!({"view":"history","file":file["file"],"filter":"first"})).await?;
	assert_eq!(hit["items"][0]["matched"], true);
	assert_eq!(hit["items"][0]["size"], "41");
	assert_eq!(hit["items"][1]["matched"], false);
	let history = get(db, json!({"view":"history","file":file["file"],"criteria":{"min":42}})).await?;
	assert_eq!(history["items"].as_array().unwrap().len(), 1);
	assert_eq!(history["items"][0]["mode"], "0644");
	assert_eq!(history["items"][0]["mtime"], "2000000000");
	Ok(file.clone())
}
