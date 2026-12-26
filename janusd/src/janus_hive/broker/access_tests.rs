// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use serde_json::{from_value, json};

#[tokio::test]
async fn distinguish_authenticated_endpoints_and_retire_old_routes() {
	let b = Arc::new(Broker {
		clients: BTreeMap::from([("member".into(), "Laptop".into())]),
		peers: BTreeMap::new(),
		book: Mutex::new(None),
		changed: Notify::new(),
		own: watch::Sender::new(None),
	});
	let peer = |id: &str, server| ConnectInfo(Counter(Default::default(), id.into(), server));
	let client = peer("member", false);
	let replica = peer("server", true);
	assert_eq!(b.name(&client.0), Ok("Laptop"));
	assert_eq!(b.name(&replica.0), Err(Code::FORBIDDEN));
	assert_eq!(b.name(&peer("removed", false).0), Err(Code::FORBIDDEN));
	let state = State(b);
	assert_eq!(
		stream::list(state.clone(), client.clone()).await.err(),
		Some(Code::FORBIDDEN)
	);
	let relay = |id: &str| Json(from_value(json!({"device":id,"vote":{"id":"abc","allow":true}})).unwrap());
	assert_eq!(
		vote::relay(state.clone(), client, relay("member")).await.err(),
		Some(Code::FORBIDDEN)
	);
	assert_eq!(
		vote::relay(state.clone(), replica.clone(), relay("removed"))
			.await
			.err(),
		Some(Code::FORBIDDEN)
	);
	assert_eq!(
		vote::relay(state, replica, relay("member")).await.err(),
		Some(Code::GONE)
	);
}

#[test]
fn reject_client_supplied_identity() {
	assert!(from_value::<api::Origin>(json!({"peer":"127.0.0.1","client":"server"})).is_err());
	assert!(from_value::<api::Origin>(json!({"peer":"host"})).is_err());
	assert!(from_value::<vote::Vote>(json!({"id":"abc","allow":true,"device":"other"})).is_err());
}
