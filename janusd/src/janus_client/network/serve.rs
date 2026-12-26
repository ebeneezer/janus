// SPDX-License-Identifier: GPL-3.0-or-later
//! Retire previous listeners and close open streams when the binding changes.
use super::{CancellationToken, Router, Ui, bind::Listener, https};
use tokio::{
	task::JoinSet,
	time::{Duration, sleep},
};
mod connection;
type Certificates = https::Live;

impl Ui {
	pub(super) fn start(&mut self, app: &Router, stop: &mut CancellationToken, certs: &Certificates) {
		stop.cancel();
		*stop = CancellationToken::new();
		for socket in self.sockets.drain(..) {
			tokio::spawn(run(socket, app.clone(), stop.clone(), certs.clone()));
		}
	}
}
async fn run((socket, reach): Listener, app: Router, stop: CancellationToken, certs: Certificates) {
	let mut connections = JoinSet::new();
	loop {
		tokio::select! {
		  biased;
		  _=stop.cancelled()=>break,
		  Some(_)=connections.join_next()=>{},
		  result=socket.accept(),if connections.len()<128=>{
			let Ok((stream,peer))=result else{sleep(Duration::from_millis(100)).await;continue};
			let Ok(local)=stream.local_addr() else{continue};
			let link=super::session::Link{local,peer:peer.ip().to_canonical(),reach};
			let Some(tls)=certs.borrow().clone() else {continue};
			connections.spawn(connection::run(stream,link,tls,app.clone(),stop.clone()));
		  }
		}
	}
	drop(socket);
	let _ = tokio::time::timeout(Duration::from_secs(1), connections.join_all()).await;
}
