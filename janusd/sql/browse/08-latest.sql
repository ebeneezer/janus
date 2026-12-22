-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN ISOLATION LEVEL REPEATABLE READ;
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
SET LOCAL maintenance_work_mem='512MB';
SET LOCAL work_mem='256MB';
SET LOCAL jit=off;
-- A shared block occurs most recently in one published archive.
CREATE TEMP TABLE block_head ON COMMIT DROP AS
 WITH ranked AS (
  SELECT archive_id,row_number() OVER(ORDER BY started_at,borg_id,archive_id)::int AS rank
  FROM published
 )
 SELECT DISTINCT ON (block_id) block_id,archive_id,first_entry,rank
 FROM ranked JOIN archive_block USING(archive_id)
 ORDER BY block_id,rank DESC,first_entry DESC;
ANALYZE block_head;
CREATE TABLE latest AS
 SELECT DISTINCT ON (v.file_id) v.file_id,m.version_id,b.archive_id,
 b.first_entry+m.item_no AS ordinal,coalesce(v.stored_size,p.size_bytes,0) AS bytes
 FROM block_head b JOIN member m USING(block_id)
 JOIN file_version v USING(version_id) LEFT JOIN payload p USING(payload_id)
 ORDER BY v.file_id,b.rank DESC,b.first_entry+m.item_no DESC;
ALTER TABLE latest ADD PRIMARY KEY(file_id);
ANALYZE latest;
CREATE TEMP TABLE direct_members ON COMMIT DROP AS
 SELECT n.origin_id,n.parent AS path,count(*) AS files,sum(l.bytes)::bigint AS bytes
 FROM node n JOIN latest l USING(file_id)
 WHERE NOT n.folder AND n.leaf GROUP BY n.origin_id,n.parent;
ANALYZE direct_members;
