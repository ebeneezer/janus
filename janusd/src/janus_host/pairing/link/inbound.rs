// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(crate) async fn receive(socket: tokio_rustls::server::TlsStream<TcpStream>) -> Result<()> {
	let source = socket.get_ref().0.peer_addr()?.ip();
	let mut s: wire::Pipe = Box::new(socket);
	let (code, peer): (String, Card) = wire::read(&mut s, 16384).await?;
	invite::verify_code(&code, false)?;
	let file = File::load()?;
	let c = &file.cfg;
	if peer.address.ip() != source
		|| !c.clients.is_empty()
		|| !c.replicas.is_empty()
		|| invite::visible(&file.raw).is_none()
	{
		return Err("unavailable server".into());
	}
	let mut proof = wire::accept(s, &peer).await?;
	let own = issue::card(c)?;
	let mut doc = config::document(&file, &own, &peer)?;
	wire::write(&mut proof, &own).await?;
	let mut link = wire::connect(proof, &own, &peer.ca, peer.address).await?;
	let seeds: config::Seeds = wire::read(&mut link, 65535).await?;
	seeds.apply(c, &mut doc)?;
	config::check(&doc)?;
	link.write_u8(1).await?;
	link.flush().await?;
	if link.read_u8().await? != 1 {
		return Err("no commit".into());
	}
	let guard = WRITER.lock().await;
	if File::load()?.raw != file.raw || invite::consume(&code)?.as_deref() != Some(&file.raw) {
		return Err("founding invitation changed".into());
	}
	// The outer socket deadline must never cancel an in-progress settings write.
	tokio::spawn(async move {
		let result = config::install(&file, doc).await;
		drop(guard);
		result
	})
	.await??;
	link.write_u8(1).await?;
	link.flush().await?;
	Ok(())
}
