// SPDX-License-Identifier: GPL-3.0-or-later
use super::model::{Action, Definition};
use std::collections::{HashMap, HashSet};

fn name(s: &str) -> bool {
	!s.contains('\0') && janusd::janus_ident::validate_name(s).is_ok()
}
fn absolute(s: &str) -> bool {
	s.starts_with('/') && s.len() <= 4096 && !s.contains('\0') && !s.split('/').any(|p| matches!(p, "." | ".."))
}

impl Definition {
	pub fn valid(&self, now: u64) -> bool {
		if self.schema_version != 1
			|| !name(&self.server)
			|| self.name.as_deref().is_some_and(super::model::bad_label)
			|| self.start_ms.is_some_and(|t| t <= now || t > 253402300799999)
			|| self.interval_minutes == Some(0)
			|| self
				.calendar
				.as_ref()
				.is_some_and(|c| self.interval_minutes.is_some() || !c.valid())
		{
			return false;
		}
		let mut paths = HashSet::new();
		let mut gens = HashMap::new();
		match &self.action {
			Action::Backup { repo, paths } => {
				name(repo)
					&& !paths.is_empty()
					&& paths.iter().all(|p| absolute(p))
					&& paths.iter().collect::<HashSet<_>>().len() == paths.len()
			}
			Action::Restore { target, items } => {
				absolute(target)
					&& !items.is_empty()
					&& items.iter().all(|i| {
						name(&i.repo)
							&& i.origin > 0
							&& !i.path.contains('\0')
							&& i.path.len() <= 8192
							&& i.generation.parse::<u64>().is_ok()
							&& *gens.entry(&i.repo).or_insert(&i.generation) == &i.generation
							&& paths.insert((&i.repo, i.origin, &i.path))
							&& match &i.version {
								None => i.folder,
								Some(v) => {
									!i.folder
										&& i.file.is_some_and(|f| f > 0)
										&& !i.path.is_empty()
										&& v.archive.len() == 64
										&& v.archive.bytes().all(|c| c.is_ascii_hexdigit())
										&& !v.started.is_empty()
										&& v.started.len() <= 64
								}
							}
					})
			}
		}
	}
}
