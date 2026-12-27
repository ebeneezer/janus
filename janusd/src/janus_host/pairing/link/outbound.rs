// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod proof;

pub(super) async fn start(actor: String, t: Ticket) -> Code {
	let Ok(file) = File::load() else {
		return Code::SERVICE_UNAVAILABLE;
	};
	let c = &file.cfg;
	if authorize(c, &actor).is_err() {
		return Code::FORBIDDEN;
	}
	if c.name == t.server
		|| c.replicas.contains_key(&t.server)
		|| c.clients.contains_key(&t.server)
		|| c.bind.as_deref() == Some(&t.addr.to_string())
		|| c.replicas.values().any(|a| *a == t.addr)
	{
		return Code::CONFLICT;
	}
	let Ok(own) = issue::card(c) else {
		return Code::SERVICE_UNAVAILABLE;
	};
	let Ok(Ok((mut pipe, peer))) = timeout(Duration::from_secs(12), proof::open(c, &own, &t)).await else {
		return Code::SERVICE_UNAVAILABLE;
	};
	let guard = WRITER.lock().await;
	let result = commit(&file, actor, &own, peer, &mut pipe).await;
	drop(guard);
	if result.is_ok() {
		Code::NO_CONTENT
	} else {
		Code::SERVICE_UNAVAILABLE
	}
}
async fn commit(file: &File, actor: String, own: &Card, peer: Card, pipe: &mut wire::Pipe) -> Result<()> {
	if File::load()?.raw != file.raw {
		return Err("membership changed".into());
	}
	config::check(&config::document(file, own, &peer)?)?;
	let pending = pending::Intent::stage(file, actor, own, peer).await?;
	let ack = async {
		pipe.write_u8(1).await?;
		pipe.flush().await?;
		pipe.read_u8().await
	};
	let confirmed = matches!(timeout(Duration::from_secs(6), ack).await, Ok(Ok(1)));
	pending.finish(confirmed).await
}
