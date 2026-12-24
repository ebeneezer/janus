-- SPDX-License-Identifier: GPL-3.0-or-later
-- An old directory is complete only while the original source inventory
-- remains available. Never add a new file from a later generation.
WITH RECURSIVE pinned AS MATERIALIZED (
 SELECT g.archive_id,p.started_at,p.borg_id FROM retained g LEFT JOIN published p USING(archive_id)
 WHERE g.name=$1 AND g.generation_id::text=$2 AND g.origin_id=$3
), tree AS (
 SELECT path,file_id,folder FROM node WHERE origin_id=$3 AND
 (($5::bool AND ($4='' OR path=$4)) OR (NOT $5 AND path=$4 AND file_id=$6))
 UNION ALL
 SELECT k.path,k.file_id,k.folder FROM tree t CROSS JOIN LATERAL (
  SELECT path,file_id,folder FROM node WHERE origin_id=$3 AND parent=t.path OFFSET 0
 ) k WHERE $5 AND $4<>'' AND t.folder
)
SELECT DISTINCT ON(n.file_id) encode(a.borg_id,'hex'),(ab.first_entry+m.item_no)::bigint,
 decode(n.path,'escape'),coalesce(c.size,0)::bigint,c.mtime_ns
FROM tree n JOIN file_version v USING(file_id)
 JOIN member m USING(version_id) JOIN archive_block ab USING(block_id)
 JOIN pinned a USING(archive_id) JOIN criteria c USING(version_id)
WHERE a.borg_id IS NOT NULL AND
 (($5 AND NOT EXISTS(SELECT FROM pinned WHERE borg_id IS NULL))
 OR (NOT $5 AND a.borg_id=decode($7,'hex') AND ab.first_entry+m.item_no=$8::bigint))
ORDER BY n.file_id,a.started_at DESC,a.borg_id DESC,ab.first_entry+m.item_no DESC
LIMIT 250001
