// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(l: &Lab, a: &Node, data: &[u8]) {
	let source = l.p("src").strip_prefix("/").unwrap().to_owned();
	let archives = decode(&l.borg(&["list", "--json", "./repo"]));
	assert_eq!(archives["archives"].as_array().unwrap().len(), 1);
	let archive = format!("./repo::{}", archives["archives"][0]["name"].as_str().unwrap());
	let bytes = l.borg(&["extract", "--stdout", &archive, source.join("ä").to_str().unwrap()]);
	assert!(bytes == data);
	until(18, || {
		l.sql("SELECT count(*) FROM catalog.archive") == "1"
			&& l.sql("SELECT count(*) FROM janus_browse.published") == "1"
	});
	let row = l.sql("SELECT generation_id,origin_id FROM janus_browse.snapshot CROSS JOIN catalog.origin");
	let (generation, id) = row.split_once('|').unwrap();
	let origin = id.parse::<i32>().unwrap();
	let item = json!({"repo":"sample","generation":generation,"origin":origin,"path":source,"folder":true});
	let task = json!({"schema_version":1,"server":"one","action":{"kind":"restore","items":[item],"target":l.p("out")}});
	a.put(&entry("b"), &task);
	let dest = l.p("out").join(source);
	fs::create_dir_all(&dest).unwrap();
	symlink("/not/a/destination", dest.join("rel")).unwrap();
	a.run(&a.get(DEF)[1]);
	a.completed("b");
	links::check(&dest);
	assert!(fs::read(dest.join("ä")).unwrap() == data);
}
