// SPDX-License-Identifier: GPL-3.0-or-later
#[path = "../../packaging/update/manual.rs"]
mod manual;
#[path = "../../packaging/update/sources.rs"]
mod sources;
#[path = "../../packaging/update/version.rs"]
mod version;
use aws_lc_rs::signature::Ed25519KeyPair;
use std::{
	fs::File,
	io::{BufReader, Write},
	path::PathBuf,
};
#[path = "../../packaging/update/platform.rs"]
#[allow(dead_code)]
mod platform;
#[path = "../../packaging/update/target.rs"]
mod target;
use version::LIMIT;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
	let args: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
	let [root, binary, key, dest] = args.as_slice() else {
		return Err("ROOT BINARY KEY OUTPUT".into());
	};
	let n = version::build(binary).await?;
	if n != version::number(env!("CARGO_PKG_VERSION"))? {
		return Err("wrong build version".into());
	}
	manual::check(root, None)?;
	let abi = target::identify(binary).await?;
	if dest.file_name().is_none_or(|f| {
		f != format!(
			"janusd-linux-x86_64-{}.janus",
			if abi == platform::GNU { "gnu" } else { "musl" }
		)
		.as_str()
	}) {
		return Err("wrong filename".into());
	}
	let mut data = vec![0; 64];
	data.extend_from_slice(abi);
	data.extend(n.to_be_bytes());
	data.extend(sources::archive(&root.join("web"), binary)?);
	if data.len() > LIMIT {
		return Err("package exceeds 32 MiB".into());
	}
	let pem = rustls_pemfile::private_key(&mut BufReader::new(File::open(key)?))?.ok_or("missing private key")?;
	let signer = Ed25519KeyPair::from_pkcs8(pem.secret_der()).map_err(|_| "invalid Ed25519 key")?;
	let sig = signer.sign(&data[64..]);
	data[..64].copy_from_slice(sig.as_ref());
	let mut tmp = tempfile::NamedTempFile::new_in(dest.parent().ok_or("bad output path")?)?;
	tmp.write_all(&data)?;
	tmp.as_file().sync_all()?;
	tmp.persist(dest)?;
	println!("Signed {n}");
	Ok(())
}
