// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn signers<'a>(env: &mut Env<'a>, info: &JObject) -> Result<JObject<'a>> {
	let signing = env
		.get_field(
			info,
			jni_str!("signingInfo"),
			jni_sig!("Landroid/content/pm/SigningInfo;"),
		)?
		.l()?;
	Ok(env
		.call_method(
			signing,
			jni_str!("getApkContentsSigners"),
			jni_sig!("()[Landroid/content/pm/Signature;"),
			&[],
		)?
		.l()?)
}

pub(super) fn check(env: &mut Env, owner: &JObject, path: Option<&str>) -> Result<u32> {
	let manager = env
		.call_method(
			owner,
			jni_str!("getPackageManager"),
			jni_sig!("()Landroid/content/pm/PackageManager;"),
			&[],
		)?
		.l()?;
	let name = env.new_string("de.oldfire.janus.preview")?;
	let sig = jni_sig!("(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;");
	let flags = Int(0x08000000);
	let active = env
		.call_method(&manager, jni_str!("getPackageInfo"), &sig, &[Object(&name), flags])?
		.l()?;
	let info = if let Some(path) = path {
		let file = env.new_string(path)?;
		let apk = env
			.call_method(
				&manager,
				jni_str!("getPackageArchiveInfo"),
				sig,
				&[Object(&file), flags],
			)?
			.l()?;
		let id = env
			.get_field(&apk, jni_str!("packageName"), jni_sig!("Ljava/lang/String;"))?
			.l()?;
		let a = signers(env, &active)?;
		let b = signers(env, &apk)?;
		if !env
			.call_method(
				&name,
				jni_str!("equals"),
				jni_sig!("(Ljava/lang/Object;)Z"),
				&[Object(&id)],
			)?
			.z()?
			|| !env
				.call_static_method(
					jni_str!("java/util/Arrays"),
					jni_str!("equals"),
					jni_sig!("([Ljava/lang/Object;[Ljava/lang/Object;)Z"),
					&[Object(&a), Object(&b)],
				)?
				.z()?
		{
			return Err("wrong Android package or signer".into());
		}
		apk
	} else {
		active
	};
	Ok(env
		.call_method(info, jni_str!("getLongVersionCode"), jni_sig!("()J"), &[])?
		.j()?
		.try_into()?)
}
