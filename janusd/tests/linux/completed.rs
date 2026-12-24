// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
#[ignore = "disposable central PostgreSQL databases"]
fn completed_one_time_tasks_only() {
	let lab = Lab::database();
	let query = include_str!("../../src/janus_hive/completed.sql");
	lab.sql(
		"INSERT INTO hive.definition(server,device,id,header,body)
SELECT CASE WHEN n=10 THEN 'two' ELSE 'one' END,'dev',n::text,
 jsonb_build_object('run',jsonb_build_object('state',CASE n
  WHEN 3 THEN 'running' WHEN 4 THEN 'failed' WHEN 5 THEN 'waiting'
  WHEN 6 THEN 'stopped' ELSE 'complete' END)) ||
 CASE WHEN n=9 THEN '{}'::jsonb ELSE jsonb_build_object('completed_ms',CASE WHEN n=2 THEN 11 ELSE 10 END) END,
 jsonb_build_object('server',CASE WHEN n=10 THEN 'two' ELSE 'one' END,
 'action',jsonb_build_object('kind',CASE WHEN n=1 THEN 'restore' ELSE 'backup' END),
 'interval_minutes',CASE WHEN n=7 THEN 5 END,'calendar',CASE WHEN n=8 THEN '{}'::jsonb END)
FROM generate_series(0,10) n;",
	);
	let run = |now: i64, cutoff: i64| {
		lab.sql(&format!(
			"PREPARE sweep AS {query} EXECUTE sweep('one',{now},{cutoff});"
		))
	};
	let ids = || lab.sql("SELECT string_agg(id,',' ORDER BY id::int) FROM hive.definition");
	run(100, 10);
	assert_eq!(ids(), "2,3,4,5,6,7,8,9,10");
	assert_eq!(
		lab.sql("SELECT header->>'completed_ms' FROM hive.definition WHERE id='9'"),
		"100"
	);
	run(189, 99);
	assert_eq!(ids(), "3,4,5,6,7,8,9,10");
	run(190, 100);
	assert_eq!(ids(), "3,4,5,6,7,8,10");
}
