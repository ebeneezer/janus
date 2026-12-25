// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

pub(super) fn link(d: &Path, code: u32) -> Result<()> {
	run("aapt2", d, &["compile", "--dir", "res", "-o", "res.zip"])?;
	run(
		"aapt2",
		d,
		&[
			"link",
			"-I",
			&env::var("ANDROID_JAR")?,
			"--manifest",
			"AndroidManifest.xml",
			"--version-code",
			&code.to_string(),
			"--version-name",
			env!("CARGO_PKG_VERSION"),
			"-o",
			"app.apk",
			"res.zip",
		],
	)
}

pub(super) fn package(d: &Path, code: u32) -> Result<()> {
	let keys = env::var("JANUS_KEYS")?;
	run(
		"apksigner",
		d,
		&[
			"sign",
			"--ks",
			&format!("{keys}/preview.p12"),
			"--ks-pass",
			&format!("file:{keys}/password"),
			"--out",
			"signed.apk",
			"aligned.apk",
		],
	)?;
	run("apksigner", d, &["verify", "--verbose", "--print-certs", "signed.apk"])?;
	run("zipalign", d, &["-c", "-P", "16", "4", "signed.apk"])?;
	let apk = fs::read(d.join("signed.apk"))?;
	let key = fs::read(env::var("JANUS_ANDROID_PUBLIC_KEY")?)?;
	let pkcs8 = fs::read(format!("{keys}/preview.der"))?;
	let packet = ota::sign(&apk, &pkcs8, code).ok_or("could not sign preview")?;
	if ota::verify(&packet, key.as_slice().try_into()?, code - 1) != Some((code, apk.as_slice()))
		|| ota::verify(&packet, key.as_slice().try_into()?, code).is_some()
	{
		return Err("invalid update package".into());
	}
	let out = Path::new("target/preview");
	fs::create_dir_all(out)?;
	fs::write(out.join("Janus-Preview.apk"), apk)?;
	fs::write(out.join("janusd-android-arm64-v8a-preview.janus"), packet)?;
	Ok(())
}
