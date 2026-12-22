-- SPDX-License-Identifier: GPL-3.0-or-later
WITH page AS MATERIALIZED (
 SELECT DISTINCT c.file_id FROM criteria c
 WHERE c.origin_id IN (SELECT origin_id FROM origin WHERE repo_id=$1)
 AND @CONDITIONS@
 AND ((($2#>>'{criteria,archive}') IS NULL AND ($2#>>'{criteria,saved}') IS NULL AND ($2#>>'{criteria,before}') IS NULL)
 OR EXISTS (SELECT FROM member m JOIN archive_block ab USING(block_id)
 JOIN published a USING(archive_id) WHERE m.version_id=c.version_id AND @ARCHIVED@))
 ORDER BY c.file_id LIMIT 101 OFFSET ($2->>'offset')::bigint
)
SELECT jsonb_build_object('origin',origin_id,'path',path,'label',label,'folder',folder,
 'leaf',leaf,'file',file_id,'count',generations)
FROM page JOIN node USING(file_id) ORDER BY file_id
