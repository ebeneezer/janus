// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) fn check(a: &Node, task: &V) {
	let path = entry("e");
	let copy = entry("f");
	a.put(&path, task);
	let rows = a.get(DEF);
	assert_eq!(rows.as_array().unwrap().len(), 1);
	assert_eq!(rows[0]["repos"], json!(["sample"]));
	assert_eq!(rows[0]["revision"], 1);
	assert_eq!(rows[0]["disabled"], false);
	let change = |rev, m, v: &V, s| a.expect(m, &format!("{path}?server=one&revision={rev}"), v, s);
	change(1, "PATCH", &json!({"disabled":true}), 204);
	assert_eq!(a.get(DEF)[0]["disabled"], true);
	assert_eq!(a.get(&path)["disabled"], true);
	change(1, "PUT", task, 409);
	change(1, "DELETE", &V::Null, 409);
	let mut edited = a.get(&path);
	edited["action"] = json!({"kind":"backup","paths":["/other"],"repo":"sample"});
	change(2, "PUT", &edited, 204);
	assert_eq!(a.get(&path), edited);
	a.put(&copy, &edited);
	change(3, "PATCH", &json!({"disabled":false}), 204);
	assert_ne!(a.get(&path)["disabled"], true);
	assert_eq!(a.get(&copy)["disabled"], true);
	change(4, "DELETE", &V::Null, 204);
	change(4, "PUT", task, 409);
	assert_eq!(a.get(&copy), edited);
	assert_eq!(a.get(DEF).as_array().unwrap().len(), 1);
	a.expect("DELETE", &copy, &V::Null, 204);
	assert_eq!(a.get(DEF), json!([]));
}
