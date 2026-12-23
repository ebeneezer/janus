// SPDX-License-Identifier: GPL-3.0-or-later
use super::devices::{Counter, Devices};
use axum::{
	extract::connect_info::Connected,
	serve::{IncomingStream, Listener},
};
use std::{io, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
	net::{TcpListener, TcpStream},
	time::timeout,
};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

pub(crate) struct Private {
	pub socket: TcpListener,
	pub acceptor: TlsAcceptor,
	pub devices: Arc<Devices>,
}

impl Listener for Private {
	type Io = TlsStream<TcpStream>;
	type Addr = (SocketAddr, Counter);
	async fn accept(&mut self) -> (Self::Io, Self::Addr) {
		loop {
			let (socket, addr) = Listener::accept(&mut self.socket).await;
			let gate = crate::janus_hive::invite::gate();
			if gate.is_none() && !self.devices.values().any(|p| p.ip == addr.ip()) {
				continue;
			}
			if let Ok(Ok(stream)) = timeout(
				Duration::from_secs(4),
				gate.as_ref().unwrap_or(&self.acceptor).accept(socket),
			)
			.await
			{
				let cert = stream.get_ref().1.peer_certificates().and_then(|x| x.first());
				if cert.is_none() && gate.is_some() {
					crate::janus_hive::invite::accept(stream);
					continue;
				}
				if let Some(p) = self
					.devices
					.values()
					.find(|p| p.ip == addr.ip() && Some(&p.cert) == cert)
				{
					return (stream, (addr, Counter(p.metric.clone(), p.id.clone(), p.replica)));
				}
			}
		}
	}
	fn local_addr(&self) -> io::Result<Self::Addr> {
		Ok((self.socket.local_addr()?, Counter(Arc::default(), String::new(), false)))
	}
}
impl Connected<IncomingStream<'_, Private>> for Counter {
	fn connect_info(s: IncomingStream<'_, Private>) -> Self {
		s.remote_addr().1.clone()
	}
}
