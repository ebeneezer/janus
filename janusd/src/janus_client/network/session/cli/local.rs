// SPDX-License-Identifier: GPL-3.0-or-later
use super::super::super::change::revision;
use super::*;
mod enroll;
pub(super) async fn handle(mut stream: UnixStream, auth: Sessions, h: Hub, origin: &str) -> Result<(), BoxError> {
	let len = stream.read_u16().await? as usize;
	if !(1..=16385).contains(&len) {
		return Err("bad length".into());
	}
	let mut buf = vec![0; len];
	stream.read_exact(&mut buf).await?;
	let op = buf[0];
	let arg = std::str::from_utf8(&buf[1..])?;
	let link = |kind: &str, token: &str| format!("{origin}/#{kind}={token}");
	let member = !h.names().is_empty();
	let out = match op {
		b'J' if !member => auth.approve(arg)?.to_owned(),
		b'F' if arg.is_empty() => link("first", &auth.initial(origin.to_string())?),
		b'E' if !member => enroll::join(auth, h, arg).await?,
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
