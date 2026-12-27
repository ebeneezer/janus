// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[test]
fn isolated_bounded_and_expiring() {
	let log = Receipts::default();
	assert_eq!(log.status(7), Err(Code::NOT_FOUND));
	let done = log.begin(7).unwrap();
	assert!(matches!(log.begin(7), Err(Code::CONFLICT)));
	let failed = log.begin(8).unwrap();
	let browser = log.clone();
	assert_eq!(browser.status(7), Err(Code::ACCEPTED));
	failed(Err(Code::SERVICE_UNAVAILABLE));
	done(Ok("hive".into()));
	assert_eq!(browser.status(8), Err(Code::SERVICE_UNAVAILABLE));
	assert_eq!(browser.status(7), Ok("hive".into()));
	assert!(matches!(browser.begin(7), Err(Code::CONFLICT)));
	assert_eq!(Receipts::default().status(7), Err(Code::NOT_FOUND));
	for id in 9..71 {
		log.begin(id).unwrap()(Err(Code::CONFLICT));
	}
	assert!(matches!(log.begin(71), Err(Code::TOO_MANY_REQUESTS)));
	log.0.lock().unwrap().get_mut(&7).unwrap().0 -= TTL;
	assert_eq!(browser.status(7), Err(Code::NOT_FOUND));
	browser.begin(71).unwrap()(Err(Code::CONFLICT));
	assert_eq!(browser.status(7), Err(Code::NOT_FOUND));
	assert_eq!(browser.status(71), Err(Code::CONFLICT));
}
