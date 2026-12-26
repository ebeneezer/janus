// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn prompt(i: usize) -> Prompt {
	let id = format!("{i:032x}");
	Prompt {
		code: id[..6].into(),
		id,
		client: "device-5".into(),
		peer: "::1".into(),
	}
}

#[test]
fn only_first_vote_and_only_creator_until_expiry() {
	let mut b = Book::default();
	for allow in [true, false] {
		let p = prompt(usize::from(allow));
		let id = p.id.clone();
		assert!(b.insert(p, "member".into()));
		assert_eq!(b.result(&id, "member"), "pending");
		assert_eq!(b.result(&id, "other"), "deny");
		assert!(b.decide(&id, allow));
		assert!(!b.decide(&id, !allow));
		for _ in 0..2 {
			assert_eq!(b.result(&id, "member"), if allow { "allow" } else { "deny" });
		}
		assert_eq!(b.result(&id, "other"), "deny");
		b.prune(Instant::now() + TTL);
		assert!(!b.decide(&id, true));
		assert_eq!(b.result(&id, "member"), "deny");
	}
}

#[test]
fn denial_releases_slot() {
	let mut b = Book::default();
	for i in 0..LIMIT {
		assert!(b.insert(prompt(i), "client".into()))
	}
	assert!(!b.insert(prompt(LIMIT), "client".into()));
	assert!(b.decide(&prompt(0).id, false));
	assert!(b.insert(prompt(LIMIT), "client".into()));
}

#[test]
fn reject_invalid_or_expired_snapshots() {
	let decode = |rows| replica::decode(&serde_json::to_vec(&rows).unwrap());
	assert_eq!(decode(vec![(prompt(0), 0)]), Some(vec![]));
	assert!(decode(vec![(prompt(0), 120001)]).is_none());
	assert!(decode(vec![(prompt(0), 5); LIMIT + 1]).is_none());
	let mut p = prompt(1);
	assert_eq!(decode(vec![(p.clone(), 20)]).unwrap()[0].0, p);
	p.code = "111111".into();
	assert!(decode(vec![(p, 1)]).is_none());
}
