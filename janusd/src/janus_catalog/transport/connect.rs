// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Remote, Result, SocketAddr, TlsConnector};
use std::time::{Duration, Instant};
use tokio::{
	net::{TcpStream, lookup_host},
	task::JoinSet,
	time::{sleep, timeout},
};
use tokio_rustls::client::TlsStream;
type Link = (TlsStream<TcpStream>, Duration);
impl Remote {
	pub(crate) async fn open(&self, tls: &TlsConnector) -> Result<Link> {
		timeout(Duration::from_secs(6), self.race(tls)).await?
	}
	async fn race(&self, tls: &TlsConnector) -> Result<Link> {
		let host = self.host.read().unwrap().clone();
		let addr = self.address;
		let start = Instant::now();
		let mut jobs: JoinSet<Result<Link>> = JoinSet::new();
		let dial = |a: SocketAddr, ms| {
			let tls = tls.clone();
			async move {
				if ms > 0 {
					sleep(Duration::from_millis(ms)).await
				}
				let stream = TcpStream::connect(a).await?;
				let latency = start.elapsed().saturating_sub(Duration::from_millis(ms));
				let link = tls.connect(addr.ip().into(), stream).await?;
				Ok((link, latency))
			}
		};
		jobs.spawn(dial(addr, 0));
		if let Some(name) = host {
			let mut resolve = std::pin::pin!(lookup_host((name.trim_end_matches('.'), addr.port())));
			let found = tokio::select! {
			 result=jobs.join_next()=>match result{Some(Ok(Ok(v)))=>return Ok(v),_=>resolve.await},
			 ips=&mut resolve=>ips,
			};
			if let Ok(ips) = found {
				for (i, a) in ips
					.filter(|a| *a != addr && !a.ip().is_unspecified() && !a.ip().is_multicast())
					.take(6)
					.enumerate()
				{
					jobs.spawn(dial(a, 125 * (1 + i as u64)));
				}
			}
		}
		while let Some(done) = jobs.join_next().await {
			if let Ok(Ok(v)) = done {
				return Ok(v);
			}
		}
		Err("no authenticated route to server".into())
	}
}
