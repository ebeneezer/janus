-- SPDX-License-Identifier: GPL-3.0-or-later
CREATE SCHEMA catalog;
SET search_path=catalog,pg_catalog;
BEGIN;
CREATE TABLE repository (repo_id int PRIMARY KEY, name text NOT NULL UNIQUE, borg_id bytea NOT NULL UNIQUE, manifest_id bytea NOT NULL);
CREATE TABLE origin (origin_id int PRIMARY KEY,repo_id int REFERENCES repository, hostname bytea NOT NULL, UNIQUE(repo_id,hostname));
CREATE TABLE archive (archive_id int PRIMARY KEY,origin_id int NOT NULL REFERENCES origin, borg_id bytea NOT NULL, archive_name bytea NOT NULL, archived_by bytea, started_at timestamptz NOT NULL, ended_at timestamptz, comment_bytes bytea, reported_files bigint, reported_size bigint, reported_csize bigint, entry_count int NOT NULL, checkpoint boolean NOT NULL, UNIQUE(origin_id,borg_id));
CREATE TABLE item_block (block_id int PRIMARY KEY, origin_id int NOT NULL REFERENCES origin, metadata_chunk bytea, byte_start int NOT NULL, byte_end int NOT NULL, item_count int NOT NULL, boundary_item boolean NOT NULL);
CREATE TABLE archive_block (archive_id int NOT NULL, first_entry int NOT NULL, block_id int NOT NULL);
CREATE TABLE member (block_id int NOT NULL, item_no int NOT NULL, version_id int NOT NULL);
CREATE TABLE file_path (file_id int NOT NULL, origin_id int NOT NULL, path_bytes bytea NOT NULL);
CREATE TABLE file_version (version_id int NOT NULL, file_id int NOT NULL, attr_id int NOT NULL, payload_id int, stored_size bigint,mtime_ns bigint,ctime_ns bigint,atime_ns bigint,birthtime_ns bigint,link_source bytea);
