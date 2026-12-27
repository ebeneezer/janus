// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::super::change::revision;
use super::*;
mod enroll;
mod first;
fn origin(name: &str, port: u16) -> String {
	let host = if name.contains(':') {
		format!("[{name}]")
	} else {
		name.into()
	};
	if port == 443 {
		format!("https://{host}")
	} else {
		format!("https://{host}:{port}")
	}
}
pub(super) async fn handle(
	mut stream: UnixStream,
	auth: Sessions,
	h: Hub,
	tls: https::Endpoint,
	port: u16,
	mut live: https::Live,
) -> Result<(), BoxError> {
	let len = stream.read_u16().await? as usize;
	if !(1..=16385).contains(&len) {
		return Err("bad length".into());
	}
	let mut buf = vec![0; len];
	stream.read_exact(&mut buf).await?;
	let op = buf[0];
	let arg = std::str::from_utf8(&buf[1..])?;
	let link = |kind: &str, token: &str| format!("{}/#{kind}={token}", origin(&tls.name, port));
	let member = !h.names().is_empty();
	let out = match op {
		b'F' if member && arg.is_empty() => first::page(&auth, live, port).await?,
		b'A' if arg.is_empty() => tls.root.ok_or("CA")?.to_string(),
		b'B' if member && arg.is_empty() => live
			.wait_for(|v| v.as_ref().is_some_and(|p| p.root.is_some()))
			.await?
			.as_ref()
			.and_then(|p| p.root.clone())
			.ok_or("no CA")?
			.to_string(),
		b'E' if !member => enroll::join(auth, h, arg).await?,
		b'P' if arg.is_empty() => tls.public.to_string(),
		b'C' | b'R' if arg.is_empty() && (op == b'C' || member) => {
			let code = revision()?;
			*auth.ticket.lock().map_err(|_| "busy")? = Some((Instant::now(), code.clone(), op == b'R'));
			if op == b'R' { link("recover", &code) } else { code }
		}
		b'I' => admit::issue(h, arg).await?,
		b'S' if !member => link("setup", &enroll::prepare(auth, arg)?),
		_ => return Err("invalid installation request".into()),
	};
	stream.write_all(out.as_bytes()).await?;
	stream.shutdown().await?;
	Ok(())
}
