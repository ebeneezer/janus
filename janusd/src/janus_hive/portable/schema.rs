// SPDX-License-Identifier: GPL-3.0-or-later
/// Administrative tables. Only completed one-off tasks receive an expiry timestamp.
pub(crate) const STATE_DDL: &[&str] = &[
	"CREATE TABLE IF NOT EXISTS js_task (
 server VARCHAR(128) NOT NULL, device VARCHAR(64) NOT NULL, id VARCHAR(32) NOT NULL,
 header LONGTEXT NOT NULL, body LONGTEXT NOT NULL, running BIGINT NOT NULL DEFAULT 0,
 completed BIGINT NOT NULL DEFAULT 0, PRIMARY KEY(server,device,id))",
	"CREATE TABLE IF NOT EXISTS js_draft (
 server VARCHAR(128) NOT NULL, device VARCHAR(64) NOT NULL,
 body LONGTEXT NOT NULL, PRIMARY KEY(server,device))",
	"CREATE TABLE IF NOT EXISTS js_preference (
 device VARCHAR(64) PRIMARY KEY, revision BIGINT NOT NULL CHECK (revision>0),
 issuer LONGTEXT NOT NULL, layout LONGTEXT NOT NULL)",
	"CREATE TABLE IF NOT EXISTS js_maintenance (
 server VARCHAR(128) NOT NULL, job VARCHAR(7) NOT NULL CHECK(job IN ('prune','compact')),
 span BIGINT NOT NULL, due BIGINT NOT NULL, report LONGTEXT, PRIMARY KEY(server,job))",
];
