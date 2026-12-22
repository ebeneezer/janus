-- SPDX-License-Identifier: GPL-3.0-or-later
CREATE TABLE attributes (attr_id int PRIMARY KEY,mode int,uid bigint,gid bigint,user_name bytea,group_name bytea,bsdflags bigint,rdev bigint,hardlink_master boolean,part int,acl_nfs4 bytea,acl_access bytea,acl_default bytea,acl_extended bytea,other_msgpack bytea,raw_attributes bytea NOT NULL);
CREATE TABLE xattr (attr_id int NOT NULL REFERENCES attributes,name_bytes bytea NOT NULL,value_bytes bytea,PRIMARY KEY(attr_id,name_bytes));
CREATE TABLE payload (payload_id int NOT NULL,repo_id int NOT NULL,num_chunks int NOT NULL,size_bytes bigint NOT NULL,compressed_bytes bigint NOT NULL);
CREATE TABLE chunk (chunk_id int NOT NULL,repo_id int NOT NULL,borg_id bytea NOT NULL,size_bytes int NOT NULL,compressed_bytes int NOT NULL);
CREATE TABLE extent (payload_id int NOT NULL, position int NOT NULL, chunk_id int NOT NULL);
COMMIT;
