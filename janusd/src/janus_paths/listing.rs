// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Item, Page, Query, access::*};
use std::{collections::BTreeSet, os::fd::AsFd, path::Path};
const SIZE: usize = 96;

pub(super) fn list(q: Query, roots: &str) -> Result<Page, ()> {
	let mut p = Page::default();
	let mut roots = roots.split(':').filter(|s| valid(s));
	if q.path.is_empty() {
		for s in roots {
			let available = open(s).is_ok_and(|d| allowed(d.as_fd(), ".", false, false));
			p.rows.push(Item {
				name: s.into(),
				file: false,
				available,
			});
		}
		return Ok(p);
	}
	if !valid(&q.path) {
		return Err(());
	}
	p.root = roots.find(|r| Path::new(&q.path).starts_with(r)).ok_or(())?.into();
	if q.plan && !q.backup {
		p.base = super::target::existing(&p.root, &q.path)?.into();
		return Ok(p);
	}
	let mut d = open(&q.path).map_err(|_| ())?;
	let dir = d.as_fd().try_clone_to_owned().map_err(|_| ())?;
	let fd = dir.as_fd();
	p.writable = allowed(fd, ".", false, true);
	let filter = q.filter.to_lowercase();
	let mut page = BTreeSet::new();
	for e in d.iter() {
		let e = e.map_err(|_| ())?;
		let Ok(name) = e.file_name().to_str() else {
			p.skipped += 1;
			continue;
		};
		if matches!(name, "." | "..") {
			continue;
		}
		if name.chars().any(char::is_control) || q.path.len() + 1 + name.len() > 4096 {
			p.skipped += 1;
			continue;
		}
		if !filter.is_empty() && !name.to_lowercase().contains(&filter) {
			continue;
		}
		let Some(file) = file(fd, &e) else {
			p.skipped += 1;
			continue;
		};
		if file && !q.backup {
			continue;
		}
		let key = (file, name.to_string());
		if q.after.as_ref().is_some_and(|k| *k >= key) {
			continue;
		}
		page.insert(key);
		if page.len() > SIZE + 1 {
			page.pop_last();
		}
	}
	if page.len() > SIZE {
		page.pop_last();
		p.next = page.last().cloned();
	}
	for (file, name) in page {
		let available = allowed(fd, &name, file, false);
		p.rows.push(Item { name, file, available });
	}
	Ok(p)
}
