-- SPDX-License-Identifier: GPL-3.0-or-later
WITH attrs AS MATERIALIZED (SELECT attr_id FROM attr_text WHERE strpos(doc,fold($2::jsonb->>'filter'))>0),
arcs AS MATERIALIZED (SELECT archive_id FROM archive_text
 WHERE repo_id=$1 AND strpos(doc,fold($2->>'filter'))>0),
hits AS (
 SELECT f.file_id FROM origin o CROSS JOIN LATERAL (
 SELECT DISTINCT file_id FROM facts f
 WHERE f.origin_id=o.origin_id AND (strpos(f.doc,fold($2->>'filter'))>0
 OR f.attr_id IN (SELECT attr_id FROM attrs))
 ORDER BY file_id LIMIT 101+($2->>'offset')::bigint
 ) f WHERE o.repo_id=$1
 UNION
 SELECT f.file_id FROM
 (SELECT DISTINCT ab.block_id FROM arcs JOIN archive_block ab USING(archive_id)) b
 CROSS JOIN LATERAL (SELECT file_id FROM block_files z WHERE z.block_id=b.block_id
 ORDER BY file_id LIMIT 101+($2->>'offset')::bigint) f
 WHERE EXISTS (SELECT FROM arcs)
), page AS MATERIALIZED (
 SELECT file_id FROM hits ORDER BY file_id LIMIT 101 OFFSET ($2->>'offset')::bigint
)
SELECT jsonb_build_object('origin',origin_id,'path',path,'label',label,'folder',folder,
 'leaf',leaf,'file',file_id,'count',generations)
FROM page JOIN node USING(file_id) ORDER BY file_id
