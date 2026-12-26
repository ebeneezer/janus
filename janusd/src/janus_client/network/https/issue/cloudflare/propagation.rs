// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Duration, Result, Transport, sleep};
use hyper::Request;
use serde_json::Value;
use tokio::time::timeout;

/// Wait for the exact publicly visible TXT value before notifying the issuer.
pub(super) async fn wait(name: &str, value: &str) -> Result<()> {
	let http = Transport::new()?;
	let url = format!("https://cloudflare-dns.com/dns-query?name={name}&type=TXT");
	timeout(Duration::from_secs(180), async {
		let mut pause = 2;
		loop {
			sleep(Duration::from_secs(pause)).await;
			let req = Request::get(&url)
				.header("Accept", "application/dns-json")
				.body(Default::default())?;
			if let Ok(reply) = http.json(req).await
				&& visible(&reply, value)
			{
				return Ok(());
			}
			pause = (pause * 2).min(15);
		}
	})
	.await?
}

fn visible(reply: &Value, value: &str) -> bool {
	reply["Status"] == 0
		&& reply["Answer"].as_array().is_some_and(|rrs| {
			rrs.iter()
				.any(|rr| rr["type"] == 16 && rr["data"].as_str().is_some_and(|txt| txt.trim_matches('"') == value))
		})
}

#[test]
fn check_publication() {
	use serde_json::json;
	let reply = json!({"Status":0,"Answer":[{"type":16,"data":"\"expected\""},{"type":1,"data":"other"}]});
	assert!(visible(&reply, "expected"));
	assert!(!visible(&reply, "other"));
	assert!(!visible(&json!({"Status":3}), "expected"));
}
