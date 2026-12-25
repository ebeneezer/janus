// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "isolated SQLite upgrade and loopback Janus processes"]
fn saved_edits() {
	let l = configured();
	let file = l.p("catalog.sqlite3");
	let at = 4_102_444_800_000u64;
	{
		let pair = l.pair();
		for (id, start) in [("a", None), ("b", Some(at)), ("c", None)] {
			pair.1.put(
				&entry(id),
				&json!({"schema_version":1,"server":"one","start_ms":start,
				"action":{"kind":"backup","paths":["/srv"],"repo":"sample"}}),
			);
		}
	}
	// Earlier edits lost their run. Keep one original copy untouched.
	let sql = |stmt: &str| output(l.cmd("sqlite3").arg(&file).args(["-cmd", ".timeout 3000", stmt]));
	sql("UPDATE js_task SET header=json_set(header,'$.revision',2) WHERE id LIKE 'a%' OR id LIKE 'b%';");
	for _ in 0..2 {
		let host = l.start("one", server::CONFIG, port(), false);
		// Count claims in this disposable store before connecting the client.
		sql(
			"CREATE TRIGGER claims AFTER UPDATE ON js_task WHEN new.running=1 AND old.running=0
		BEGIN UPDATE j_lock SET n=n+1 WHERE id=1; END;",
		);
		let client = l.client("alice", "one", &host.addr);
		until(6, || {
			client.get(DEF)[0]["run"]["error"] == "Backup destination unavailable."
		});
		let rows = client.get(DEF);
		assert_eq!(rows[0]["revision"], 2);
		assert_eq!(rows[1]["run"], json!({"state":"waiting","anchor":at,"due":at}));
		assert!(rows[2]["run"].is_null());
		assert_eq!(sql("DROP TRIGGER claims; SELECT n FROM j_lock WHERE id=1;"), b"1\n");
	}
}
