-- SPDX-License-Identifier: GPL-3.0-or-later
WITH page AS MATERIALIZED (
 SELECT ab.first_entry,m.item_no,v.file_id FROM archive_block ab
 CROSS JOIN LATERAL (SELECT item_no,version_id FROM member
  WHERE block_id=ab.block_id ORDER BY item_no OFFSET 0) m
 JOIN file_version v USING(version_id)
 WHERE ab.archive_id=(SELECT archive_id FROM published
  WHERE repo_id=$1 AND borg_id=decode($2::jsonb#>>'{criteria,archive}','hex'))
 ORDER BY ab.first_entry,m.item_no LIMIT 101 OFFSET ($2->>'offset')::bigint
)
SELECT jsonb_build_object('origin',origin_id,'path',path,'label',label,'folder',folder,
 'leaf',leaf,'file',file_id,'count',generations)
FROM page JOIN node USING(file_id) ORDER BY first_entry,item_no
