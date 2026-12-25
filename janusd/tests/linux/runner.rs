// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn restores() {
	let l = Lab::catalog();
	let data = random(16 * 1024 * 1024);
	l.write("probe", &data);
	l.borg(&["create", "-C", "none", "./repo::trial", "probe"]);
	let indexer = l.indexer();
	l.published(&indexer, 1);
	drop(indexer);
	let row = l.sql(
		"SELECT generation_id,origin_id,file_id,ordinal,encode(borg_id,'hex')
 FROM janus_browse.published JOIN janus_browse.latest USING(archive_id)",
	);
	let fields: Vec<_> = row.split('|').collect();
	assert_eq!(fields.len(), 5);
	let number = |index: usize| fields[index].parse::<i64>().unwrap();
	l.write(server::CONFIG, l.local());
	let pair = l.pair();
	let a = &pair.1;
	let save = |name: &str| {
		let mut item = json!({"repo":"sample","generation":fields[0],"origin":number(1),"file":number(2),"path":"probe","folder":false,
 "version":{"ordinal":number(3),"started":"now","archive":fields[4]}});
		if name == "b" {
			item["folder"] = json!(true);
			item["path"] = json!("");
			item["file"] = V::Null;
			item["version"] = V::Null;
		}
		let mut task =
			json!({"schema_version":1,"server":"one","action":{"kind":"restore","items":[item],"target":l.p(name)}});
		if name == "e" {
			task["interval_minutes"] = json!(1);
		}
		a.put(&entry(name), &task);
	};
	save("a");
	save("b");
	crossing::check(&l, a);
	a.monitor(2, "complete", 2);
	for n in ["a/probe", "b/probe"] {
		assert!(fs::read(l.p(n)).unwrap() == data, "{n} mismatch");
	}
	save("c");
	l.mkdir("c");
	l.write("c/probe", "untouched");
	a.arm();
	a.monitor(3, "complete", 1);
	assert!(fs::read(l.p("c/probe")).unwrap() == data);
	control::check(&l, a, save);
}
