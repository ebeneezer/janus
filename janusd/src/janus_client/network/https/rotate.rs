// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use tokio::{
	sync::watch,
	time::{Duration, sleep},
};
mod source;

/// Invalid TLS material disables only the UI. Keep scheduled work running.
pub(in super::super) fn serve(addr: SocketAddr) -> Live {
	let (tx, rx) = watch::channel(None);
	let mut current = None;
	refresh(addr, &mut current, &tx);
	tokio::spawn(async move {
		loop {
			tokio::select! {_=tx.closed()=>break,_=sleep(Duration::from_secs(60))=>{}}
			refresh(addr, &mut current, &tx);
		}
	});
	rx
}

fn refresh(addr: SocketAddr, current: &mut Option<Certificate>, tx: &watch::Sender<Option<Endpoint>>) {
	let managed = current.as_ref().is_some_and(|v| !v.local);
	let next = source::select(addr, managed).and_then(|new| {
		if Some(&new) != current.as_ref() {
			let tls = new.load()?;
			tx.send_replace(Some(tls));
			*current = Some(new);
		}
		Ok(())
	});
	if next.is_err() {
		tracing::error!(
			"HTTPS identity unavailable. Check certificate permissions, SAN, trust chain, dates and key. Retrying in 60 s."
		);
	}
}
