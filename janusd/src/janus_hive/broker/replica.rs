// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

/// Remove all copies on link loss. Only a fresh authenticated snapshot can restore them.
pub(super) async fn listen(b: Shared, name: String, peer: Remote) {
	let mut delay = 1;
	loop {
		let _ = follow(&b, &name, &peer, &mut delay).await;
		if b.edit(|book| book.copies.remove(&name)).is_err() {
			return;
		}
		tokio::time::sleep(Duration::from_secs(delay)).await;
		delay = (delay * 2).min(30);
	}
}

async fn follow(b: &Broker, name: &str, p: &Remote, delay: &mut u64) -> super::super::Result<()> {
	let (mut input, _) = wire_stream::open(p, LIST).await?;
	loop {
		let line = wire_stream::line(&mut input, 2048).await?;
		if line.len() == 1 {
			continue;
		}
		let rows = decode(&line).ok_or("invalid browser prompt")?;
		b.edit(|book| book.copies.insert(name.to_owned(), rows))
			.map_err(|_| "retired broker")?;
		*delay = 1;
	}
}

/// Bound every untrusted frame and preserve its remaining lifetime.
pub(super) fn decode(line: &[u8]) -> Option<Snapshot> {
	let rows: Vec<(Prompt, u64)> = serde_json::from_slice(line).ok()?;
	if rows.len() > LIMIT {
		return None;
	}
	let now = Instant::now();
	let mut result = vec![];
	for (p, ms) in rows {
		let ttl = Duration::from_millis(ms);
		let ip = p.peer.parse::<IpAddr>().ok()?;
		if ttl > TTL
			|| !super::super::wire::valid_id(&p.id)
			|| p.code != p.id[..6]
			|| p.client.is_empty()
			|| p.client.len() > 80
			|| !p.client.chars().all(|s| s.is_alphanumeric() || " ._-".contains(s))
			|| ip.to_string() != p.peer
			|| ip.is_unspecified()
			|| ip.is_multicast()
			|| p.id.bytes().any(|c| c.is_ascii_uppercase())
			|| result.iter().any(|(q, _): &(Prompt, Instant)| q.id == p.id)
		{
			return None;
		}
		if ms > 0 {
			result.push((p, now + ttl))
		}
	}
	Some(result)
}
