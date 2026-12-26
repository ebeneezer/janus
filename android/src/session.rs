// SPDX-License-Identifier: GPL-3.0-or-later
//! A private WebMessagePort replaces the browser-facing TCP socket.
use axum::Router;
use tokio::sync::mpsc;

mod document;
mod invoke;
mod requests;
pub(crate) const ORIGIN: &str = "https://appassets.androidplatform.net";

#[cfg(target_os = "android")]
mod channel;
#[cfg(target_os = "android")]
pub(crate) use channel::{Page, receive, start, stop};

/// Bound in-flight calls per view. Dropping the view cancels its subscriptions.
async fn serve(web: Router, mut calls: mpsc::Receiver<String>, replies: mpsc::Sender<String>) {
	let mut jobs = tokio::task::JoinSet::new();
	let mut handles = std::collections::HashMap::new();
	loop {
		tokio::select! {
			call = calls.recv() => {
				let Some(input) = call else { break };
				let Ok(call) = serde_json::from_str::<requests::Call>(&input) else { continue };
				let id = call.id;
				if call.path.is_none() {
					if let Some(handle) = handles.get(&id) {
						tokio::task::AbortHandle::abort(handle);
					}
				} else if jobs.len() >= 128 || handles.contains_key(&id) {
					if !invoke::reply(&replies, id, 429, "").await { break }
				} else {
					let task = jobs.spawn(invoke::run(web.clone(), call, replies.clone()));
					handles.insert(id,task);
				}
			}
			Some(result) = jobs.join_next(), if !jobs.is_empty() => {
				if let Ok(id) = result {
					handles.remove(&id);
				} else {
					handles.retain(|_,handle| !handle.is_finished());
				}
			}
			_ = replies.closed() => break
		}
	}
}

#[cfg(test)]
mod limits;
#[cfg(test)]
mod tests;
