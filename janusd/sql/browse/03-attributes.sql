-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN ISOLATION LEVEL REPEATABLE READ;
SET LOCAL jit=off;
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
SET LOCAL work_mem='200MB';
SET LOCAL maintenance_work_mem='512MB';
SET LOCAL timezone='UTC';
CREATE FUNCTION fold(text) RETURNS text LANGUAGE sql IMMUTABLE PARALLEL SAFE
 AS $$SELECT lower($1 COLLATE pg_catalog."unicode") COLLATE "C"$$;
CREATE TABLE attr_text AS
 SELECT attr_id,fold(concat_ws(chr(10),mode,uid,gid,display_bytes(user_name),display_bytes(group_name),
 bsdflags,rdev,hardlink_master,part,display_bytes(acl_nfs4),display_bytes(acl_access),
 display_bytes(acl_default),display_bytes(acl_extended),display_bytes(other_msgpack),
 encode(raw_attributes,'hex'),((mode>>9)&7)::text||((mode>>6)&7)||((mode>>3)&7)||(mode&7),
 CASE mode>>12 WHEN 8 THEN 'file' WHEN 10 THEN 'symlink' WHEN 1 THEN 'fifo'
 WHEN 2 THEN 'character device' WHEN 6 THEN 'block device' WHEN 12 THEN 'socket' END,x.data)) doc
 FROM attributes LEFT JOIN (
 SELECT attr_id,string_agg(concat_ws(chr(10),display_bytes(name_bytes),
 display_bytes(value_bytes),encode(value_bytes,'hex')),chr(10)) data
 FROM xattr GROUP BY attr_id) x USING(attr_id);
ALTER TABLE attr_text ADD PRIMARY KEY(attr_id);
CREATE TABLE archive_text AS
 SELECT a.archive_id,a.repo_id,fold(concat_ws(chr(10),r.name,encode(r.borg_id,'hex'),
 display_bytes(o.hostname),display_bytes(a.archive_name),encode(a.borg_id,'hex'),display_bytes(a.archived_by),
 a.started_at,a.ended_at,display_bytes(a.comment_bytes),a.reported_files,a.reported_size,
 a.reported_csize,a.entry_count,a.checkpoint)) doc FROM published a JOIN origin o USING(origin_id,repo_id)
 JOIN repository r USING(repo_id);
ALTER TABLE archive_text ADD PRIMARY KEY(archive_id);
