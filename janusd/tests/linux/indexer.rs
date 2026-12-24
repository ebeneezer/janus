// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
impl Node {
	pub(super) fn wait(&self, check: impl Fn(&V) -> bool) -> V {
		let mut row = V::Null;
		until(60, || {
			row = self.get("server")["indexer"]["repositories"]["sample"].take();
			check(&row)
		});
		row
	}
}
pub(super) fn timed(l: &Lab, name: &str, data: &[u8], secs: u64) {
	l.write(name, data);
	fs::File::open(l.p(name))
		.unwrap()
		.set_modified(UNIX_EPOCH + Duration::from_secs(secs))
		.unwrap();
}
#[test]
#[ignore = "private PostgreSQL and Borg 1.4"]
fn generations() {
	let l = Lab::catalog();
	l.mkdir("src/sub");
	let file = "src/sub/a";
	timed(&l, file, b"abc", 2_000_000_000);
	rustix::fs::setxattr(l.p(file), "user.test", b"fixture", rustix::fs::XattrFlags::empty()).unwrap();
	l.borg(&["create", "./repo::a", "src"]);
	let n = l.indexer();
	l.published(&n, 1);
	let totals = || l.sql("SELECT files,folders,bytes FROM janus_browse.totals WHERE path=''");
	assert_eq!(totals(), "1|2|3");
	assert_eq!(
		l.sql("SELECT count(*) FROM janus_browse.attr_text WHERE doc LIKE '%fixture%'"),
		"1"
	);
	timed(&l, file, b"12345", 2_100_000_000);
	l.write("src/b", "2");
	l.borg(&["create", "./repo::b", "src"]);
	l.published(&n, 2);
	let clock = |s: u64| {
		assert_eq!(
			l.sql("SELECT latest_ns FROM janus_browse.totals"),
			vec![(s * 1_000_000_000).to_string(); 3].join("\n")
		)
	};
	clock(2_100_000_000);
	assert_eq!(totals(), "2|2|6");
	assert_eq!(
		l.sql("SELECT generations FROM janus_browse.node WHERE path='src/sub/a'"),
		"2"
	);
	pins::check(&l, &n);
	l.borg(&["delete", "./repo::b"]);
	l.published(&n, 1);
	clock(2_000_000_000);
	assert_eq!(totals(), "1|2|3");
	assert_eq!(l.sql("SELECT count(*) FROM janus_browse.facts"), "1");
	safety::resume(&l, n);
}
