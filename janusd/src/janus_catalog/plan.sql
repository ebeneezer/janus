-- SPDX-License-Identifier: GPL-3.0-or-later
WITH RECURSIVE valid AS (
 SELECT repo_id FROM snapshot JOIN repository USING(repo_id,borg_id,name)
 JOIN catalog_generation USING(repo_id,manifest_id,generation_id)
 WHERE name=$1 AND generation_id::text=$2
), tree AS (
 SELECT n.path,n.file_id,n.folder FROM node n
 WHERE $5::bool AND n.origin_id=$3 AND n.path=$4
 UNION ALL
 SELECT node.path,node.file_id,node.folder FROM tree t
 CROSS JOIN LATERAL (
 SELECT path,file_id,folder FROM node WHERE origin_id=$3 AND parent=t.path OFFSET 0
 ) node WHERE t.folder
), selected AS (
 SELECT n.path,n.file_id,l.archive_id,l.ordinal,l.bytes,l.mtime_ns
 FROM (
 SELECT * FROM tree
 UNION ALL SELECT path,file_id,folder FROM node
 WHERE $5 AND $4='' AND origin_id=$3
 ) n
 CROSS JOIN LATERAL (
 SELECT archive_id,ordinal,bytes,mtime_ns FROM latest JOIN criteria USING(version_id) WHERE latest.file_id=n.file_id OFFSET 0
 ) l
 UNION ALL
 SELECT n.path,n.file_id,a.archive_id,ab.first_entry+m.item_no,coalesce(c.size,0),c.mtime_ns
 FROM node n JOIN file_version v USING(file_id)
 JOIN member m USING(version_id) JOIN archive_block ab USING(block_id)
 JOIN published a USING(archive_id) JOIN criteria c ON c.version_id=v.version_id
 WHERE NOT $5 AND n.origin_id=$3 AND n.path=$4 AND n.file_id=$6
 AND a.borg_id=decode($7,'hex') AND ab.first_entry+m.item_no=$8::bigint
)
SELECT encode(a.borg_id,'hex'),s.ordinal::bigint,decode(s.path,'escape'),s.bytes::bigint,s.mtime_ns
FROM selected s JOIN published a USING(archive_id) JOIN valid USING(repo_id)
WHERE a.origin_id=$3 LIMIT 250001
