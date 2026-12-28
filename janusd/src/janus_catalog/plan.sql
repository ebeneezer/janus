-- SPDX-License-Identifier: GPL-3.0-or-later
WITH RECURSIVE valid AS (
 SELECT repo_id FROM snapshot JOIN repository USING(repo_id,borg_id,name)
 JOIN catalog_generation USING(repo_id,manifest_id,generation_id)
 WHERE name=$1 AND generation_id::text=$2
), tree AS (
 SELECT path,file_id,folder FROM node
 WHERE $5::bool AND origin_id=$3 AND ($4='' OR path=$4)
 UNION ALL
 SELECT k.path,k.file_id,k.folder FROM tree t
 CROSS JOIN LATERAL (
 SELECT path,file_id,folder FROM node WHERE origin_id=$3 AND parent=t.path OFFSET 0
 ) k WHERE $4<>'' AND t.folder
), selected AS (
 SELECT file_id,version_id,archive_id,ordinal FROM tree JOIN latest USING(file_id)
 UNION ALL
 SELECT n.file_id,v.version_id,a.archive_id,ab.first_entry+m.item_no
 FROM node n JOIN file_version v USING(file_id)
 JOIN member m USING(version_id) JOIN archive_block ab USING(block_id)
 JOIN published a USING(archive_id)
 WHERE NOT $5 AND n.origin_id=$3 AND n.path=$4 AND n.file_id=$6
 AND a.borg_id=decode($7,'hex') AND ab.first_entry+m.item_no=$8::bigint
), chosen AS (
 SELECT s.*,a.borg_id FROM selected s JOIN published a USING(archive_id) JOIN valid USING(repo_id)
 WHERE a.origin_id=$3 LIMIT 250001
)
