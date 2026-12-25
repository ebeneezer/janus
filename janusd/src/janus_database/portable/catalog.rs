// SPDX-License-Identifier: GPL-3.0-or-later
//! Stable archive history and the current browse projection.
pub(super) const TABLES: &[&str] = &[
	"j_repo (rid BIGINT PRIMARY KEY,name VARCHAR(255) NOT NULL UNIQUE,borg VARCHAR(64) NOT NULL UNIQUE,
 manifest VARCHAR(64),generation BIGINT NOT NULL)",
	"j_origin (oid BIGINT PRIMARY KEY,rid BIGINT NOT NULL,host LONGTEXT NOT NULL)",
	"j_archive (rid BIGINT NOT NULL,aid VARCHAR(64) NOT NULL,oid BIGINT NOT NULL,title LONGTEXT NOT NULL,
 started BIGINT NOT NULL,ended BIGINT NOT NULL,meta LONGBLOB NOT NULL,doc LONGTEXT NOT NULL,PRIMARY KEY(rid,aid))",
	"j_gen (rid BIGINT NOT NULL,generation BIGINT NOT NULL,aid VARCHAR(64) NOT NULL,
 PRIMARY KEY(rid,generation,aid))",
	"j_file (fid BIGINT PRIMARY KEY,oid BIGINT NOT NULL,pid BIGINT,raw LONGBLOB NOT NULL,
 path_hash BINARY(32) NOT NULL,path LONGTEXT NOT NULL,parent LONGTEXT NOT NULL,label LONGTEXT NOT NULL,
 folded_path LONGTEXT NOT NULL,folded_label LONGTEXT NOT NULL)",
	"j_entry (rid BIGINT NOT NULL,aid VARCHAR(64) NOT NULL,ordinal BIGINT NOT NULL,fid BIGINT NOT NULL,
 mode BIGINT,bytes BIGINT,mtime BIGINT,uid BIGINT,gid BIGINT,uname LONGTEXT,gname LONGTEXT,
 doc LONGTEXT NOT NULL,meta LONGBLOB NOT NULL,PRIMARY KEY(rid,aid,ordinal))",
	"j_node (fid BIGINT PRIMARY KEY,oid BIGINT NOT NULL,folder BIGINT NOT NULL,leaf BIGINT NOT NULL,
 versions BIGINT NOT NULL,aid VARCHAR(64),ordinal BIGINT,files BIGINT NOT NULL,folders BIGINT NOT NULL,
 bytes BIGINT NOT NULL,latest_ns BIGINT)",
];
pub(super) const INDEXES: &[&str] = &[
	"origin_repo ON j_origin(rid)",
	"file_hash ON j_file(oid,path_hash)",
	"children ON j_file(oid,parent(160))",
	"siblings ON j_file(pid)",
	"history ON j_entry(fid,rid,aid)",
	"tree_origin ON j_node(oid)",
];
