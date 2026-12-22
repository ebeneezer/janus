-- SPDX-License-Identifier: GPL-3.0-or-later
DELETE FROM choice l USING touched t WHERE l.file_id=t.file_id;
INSERT INTO choice(file_id,version_id,archive_id,ordinal,bytes)
 SELECT DISTINCT ON(file_id) file_id,version_id,archive_id,ordinal,coalesce(size,0)
 FROM live ORDER BY file_id,started_at DESC,borg_id DESC,ordinal DESC;
CREATE TEMP TABLE current_nodes ON COMMIT DROP AS
 SELECT origin_id,file_id,display_bytes(path_bytes) AS path,folder,leaf,generations
 FROM file_path JOIN (
 SELECT file_id,bool_or(kind=4) folder,bool_or(kind<>4) leaf,sum(n)::bigint generations
 FROM live GROUP BY file_id
 ) newfile USING(file_id)
 UNION ALL
 SELECT n.origin_id,n.file_id,n.path,n.folder,n.leaf,n.generations
 FROM prior_nodes n WHERE n.file_id IS NOT NULL AND NOT EXISTS(SELECT FROM touched t WHERE t.file_id=n.file_id);
CREATE INDEX ON current_nodes(origin_id,path);
ANALYZE current_nodes;
CREATE TEMP TABLE branches ON COMMIT DROP AS WITH RECURSIVE ancestry AS (
 (SELECT origin_id,left(path,length(path)-strpos(reverse(path),'/')) AS path FROM current_nodes WHERE strpos(path,'/')>0
 UNION
 SELECT s.origin_id,s.path FROM scope s WHERE EXISTS (
 SELECT FROM path_state n WHERE n.origin_id=s.origin_id AND n.parent=s.path
 AND NOT EXISTS(SELECT FROM scope c WHERE c.origin_id=n.origin_id AND c.path=n.path)))
 UNION
 SELECT origin_id,left(path,length(path)-strpos(reverse(path),'/')) FROM ancestry WHERE strpos(path,'/')>0
)
SELECT origin_id,path FROM ancestry;
CREATE UNIQUE INDEX ON branches(origin_id,path);
ANALYZE branches;
