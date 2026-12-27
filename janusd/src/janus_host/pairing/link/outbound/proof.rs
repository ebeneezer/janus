// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) async fn open(c: &Server, own: &Card, t: &Ticket) -> Result<(wire::Pipe, Card)> {
	let ca = Identity::from([("ca.pem".into(), t.ca.clone())]);
	let gate = tls::connect(&ca, false)?;
	// Replication requires the configured source IP on both ends.
	let remote = Remote::new(t.addr, gate, None);
	let (socket, _) = remote.open(&remote.tls).await?;
	if socket.get_ref().0.local_addr()?.ip() != own.address.ip() {
		return Err("replication address mismatch".into());
	}
	let mut s: wire::Pipe = Box::new(socket);
	s.write_all(b"SR").await?;
	wire::write(&mut s, &(&t.code, own)).await?;
	let mut proof = wire::connect(s, own, &t.ca, t.addr).await?;
	let peer: Card = wire::read(&mut proof, 16384).await?;
	if peer.name != t.server
		|| peer.address != t.addr
		|| tls::decode(peer.ca.as_bytes())? != tls::decode(t.ca.as_bytes())?
	{
		return Err("server did not match QR".into());
	}
	let mut link = wire::accept(proof, &peer).await?;
	wire::write(&mut link, &config::Seeds::snapshot(c)?).await?;
	if link.read_u8().await? != 1 {
		return Err("candidate declined".into());
	}
	Ok((link, peer))
}
