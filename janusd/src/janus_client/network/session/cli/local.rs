// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::super::change::revision;
use super::*;
mod enroll;

pub(super) async fn handle(
	mut stream: UnixStream,
	auth: Sessions,
	h: Hub,
	tls: https::Endpoint,
	port: u16,
	mut live: https::Live,
) -> Result<(), BoxError> {
	let len = stream.read_u16().await? as usize;
	if len == 0 || len > 16385 {
		return Err("bad length".into());
	}
	let mut buf = vec![0; len];
	stream.read_exact(&mut buf).await?;
	let op = buf[0];
	let arg = std::str::from_utf8(&buf[1..])?;
	let name = tls.name;
	let link = |kind: &str, token: &str| {
		let host = if name.contains(':') {
			format!("[{name}]")
		} else {
			name.to_string()
		};
		format!("https://{host}:{port}/#{kind}={token}")
	};
	let out = match op {
		b'A' if arg.is_empty() => tls.root.ok_or("CA")?.to_string(),
		b'B' if arg.is_empty() && !h.names().is_empty() => live
			.wait_for(|v| v.as_ref().is_some_and(|p| p.root.is_some()))
			.await?
			.as_ref()
			.and_then(|p| p.root.clone())
			.ok_or("no active Hive CA")?
			.to_string(),
		b'E' if h.names().is_empty() => enroll::join(auth, h, arg).await?,
		b'P' if arg.is_empty() => tls.public.to_string(),
		b'C' | b'R' if arg.is_empty() && (op == b'C' || !h.names().is_empty()) => {
			let code = revision()?;
			*auth.ticket.lock().map_err(|_| "busy")? = Some((Instant::now(), code.clone()));
			if op == b'R' { link("recover", &code) } else { code }
		}
		b'I' => admit::issue(h, arg).await?,
		b'S' if h.names().is_empty() => {
			admit::validate(arg)?;
			let token = revision()?;
			setup::expire(auth.setup.clone());
			let mut slot = auth.setup.try_lock().map_err(|_| "busy")?;
			*slot = Some(setup::Grant {
				token: token.clone(),
				ticket: arg.to_owned(),
				expiry: Instant::now() + Duration::from_secs(600),
				scope: None,
			});
			link("setup", &token)
		}
		_ => return Err("invalid installation request".into()),
	};
	stream.write_all(out.as_bytes()).await?;
	stream.shutdown().await?;
	Ok(())
}
