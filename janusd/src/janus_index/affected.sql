-- SPDX-License-Identifier: GPL-3.0-or-later
CREATE TEMP TABLE touched ON COMMIT DROP AS
 SELECT DISTINCT file_id FROM dirty JOIN member USING(block_id) JOIN file_version USING(version_id);
CREATE UNIQUE INDEX ON touched(file_id);
ANALYZE touched;
CREATE TEMP TABLE live ON COMMIT DROP AS
 SELECT v.file_id,v.version_id,v.attr_id,k.n,b.archive_id,first_entry+item_no AS ordinal,
 started_at,b.borg_id,t.mode>>12 kind,coalesce(v.stored_size,p.size_bytes) size
 FROM touched JOIN file_version v USING(file_id) JOIN member USING(version_id)
 JOIN tip b USING(block_id) JOIN blocks k USING(block_id) JOIN attributes t USING(attr_id)
 LEFT JOIN payload p USING(payload_id);
CREATE INDEX ON live(file_id);
ANALYZE live;
CREATE TEMP TABLE scope ON COMMIT DROP AS WITH RECURSIVE paths(origin_id,path) AS (
 SELECT origin_id,display_bytes(path_bytes) FROM touched JOIN file_path USING(file_id)
 UNION
 SELECT origin_id,left(path,length(path)-strpos(reverse(path),'/')) FROM paths WHERE strpos(path,'/')>0
)
SELECT * FROM paths;
CREATE UNIQUE INDEX ON scope(origin_id,path);
ANALYZE scope;
CREATE TEMP TABLE prior_nodes ON COMMIT DROP AS SELECT n.*,coalesce(l.bytes,0) bytes
 FROM scope JOIN path_state n USING(origin_id,path) LEFT JOIN choice l USING(file_id);
CREATE INDEX ON prior_nodes(origin_id,path);
ANALYZE prior_nodes;
