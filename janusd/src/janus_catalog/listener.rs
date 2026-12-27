// SPDX-License-Identifier: GPL-3.0-or-later
//! Verify the TLS proof of possession before consulting the exact device pin.
use super::devices::{Counter, Devices};
use crate::janus_hive::invite;
use std::sync::{Arc, LazyLock};
use tokio::{
	net::TcpStream,
	sync::Semaphore,
	time::{Duration, timeout},
};
use tokio_rustls::{TlsAcceptor, server::TlsStream};
use tokio_util::sync::CancellationToken;

type Session = (TlsStream<TcpStream>, Counter, CancellationToken);
static ENROLL: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(8)));

/// Anonymous handshakes never reach the authenticated API.
pub(crate) async fn handshake(socket: TcpStream, tls: TlsAcceptor, devices: Arc<Devices>) -> Option<Session> {
	let ip = socket.peer_addr().ok()?.ip();
	let gate = invite::gate();
	let stream = timeout(Duration::from_secs(4), gate.as_ref().unwrap_or(&tls).accept(socket))
		.await
		.ok()?
		.ok()?;
	let Some(cert) = stream.get_ref().1.peer_certificates().and_then(|x| x.first()) else {
		let vacant = devices.is_empty();
		if !vacant {
			gate?;
		}
		invite::accept(stream, vacant, ENROLL.clone().try_acquire_owned().ok()?);
		return None;
	};
	let p = devices
		.values()
		.find(|p| p.cert == *cert && (!p.replica || p.ip == ip))?;
	Some((
		stream,
		Counter(p.metric.clone(), p.id.clone(), p.replica),
		p.revoked.clone(),
	))
}
