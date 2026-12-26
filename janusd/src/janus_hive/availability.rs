// SPDX-License-Identifier: GPL-3.0-or-later
//! Each client reports the last authenticated Borg series to all its browsers.
use super::{Arc, BTreeMap, Hub, Json, State};
use std::sync::RwLock;

type Series = BTreeMap<String, Option<String>>;
pub(super) type Exclusions = Arc<RwLock<BTreeMap<String, super::feed::Report>>>;
pub(super) type Map = Arc<RwLock<Series>>;
pub(super) async fn read(State(h): State<Hub>) -> Json<Series> {
	Json(h.availability.read().unwrap().clone())
}
impl Hub {
	pub(super) fn exclusions(&self, host: &str, next: Option<super::feed::Report>) {
		let mut map = self.exclusions.write().unwrap();
		if map.get(host) == next.as_ref() {
			return;
		}
		if let Some(row) = next {
			map.insert(host.into(), row);
		} else {
			map.remove(host);
		}
		drop(map);
		self.changed();
	}
	pub(super) fn report(&self, host: &str, series: Option<String>, reconnected: bool) {
		let mut map = self.availability.write().unwrap();
		if !reconnected && map.get(host) == Some(&series) {
			return;
		}
		map.insert(host.into(), series);
		drop(map);
		self.changed();
	}
}

pub(super) async fn events(State(h): State<Hub>) -> impl axum::response::IntoResponse {
	use axum::response::{
		Sse,
		sse::{Event, KeepAlive},
	};
	let rx = h.revision.subscribe();
	let events = futures_util::stream::unfold((h, rx, true), |(h, mut rx, first)| async move {
		if !first {
			rx.changed().await.ok()?;
		}
		rx.borrow_and_update();
		let snap = serde_json::json!({"exclusions":*h.exclusions.read().unwrap(),"browsers":h.requests(),"names":h.names(),"series":*h.availability.read().unwrap()});
		let e = Event::default().json_data(snap).ok()?;
		Some((Ok::<_, std::convert::Infallible>(e), (h, rx, false)))
	});
	Sse::new(events).keep_alive(KeepAlive::default())
}
