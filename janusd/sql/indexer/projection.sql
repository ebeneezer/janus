-- SPDX-License-Identifier: GPL-3.0-or-later
-- One-time change after browse/09. Keep the two reader interfaces stable.
BEGIN;
SET LOCAL lock_timeout='3s';
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
CREATE TABLE tip AS
 SELECT DISTINCT ON(block_id) block_id,a.origin_id,a.archive_id,first_entry,started_at,a.borg_id
 FROM archive_block JOIN published a USING(archive_id)
 ORDER BY block_id,started_at DESC,a.borg_id DESC,first_entry DESC;
ALTER TABLE tip ADD PRIMARY KEY(block_id);
ANALYZE tip;
-- Resolve the current occurrence at read time. A shared block can gain
-- thousands of latest occurrences without changing the chosen versions.
ALTER TABLE latest RENAME TO choice;
CREATE VIEW latest AS
 SELECT c.file_id,c.version_id,x.archive_id,x.ordinal,c.bytes FROM choice c
 CROSS JOIN LATERAL (
  SELECT t.archive_id,t.first_entry+m.item_no ordinal
  FROM member m JOIN tip t USING(block_id) WHERE m.version_id=c.version_id
  ORDER BY t.started_at DESC,t.borg_id DESC,ordinal DESC LIMIT 1
 ) x;
ALTER TABLE node RENAME TO path_state;
CREATE VIEW node AS
 SELECT s.origin_id,s.file_id,s.folder,s.leaf,
 coalesce((SELECT sum(b.n) FROM file_version v JOIN member m USING(version_id)
 JOIN blocks b USING(block_id) WHERE v.file_id=s.file_id),0) generations,
 s.path,s.parent,s.label FROM path_state s;
CREATE VIEW retained AS
 SELECT r.name,g.generation_id,a.archive_id,a.origin_id
 FROM repository r JOIN catalog_generation g USING(repo_id)
 JOIN generation_archive USING(generation_id) JOIN archive a USING(archive_id);
GRANT SELECT ON node, latest, retained TO janusd_reader;
COMMIT;
