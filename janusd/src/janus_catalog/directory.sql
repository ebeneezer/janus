-- SPDX-License-Identifier: GPL-3.0-or-later
WITH origins AS MATERIALIZED (
 SELECT origin_id,display_bytes(hostname) name FROM origin o WHERE repo_id=$1 AND EXISTS (SELECT FROM published p WHERE p.origin_id=o.origin_id)
), src AS (
 SELECT origin_id,name FROM origins WHERE origin_id=($2::jsonb->>'origin')::int
 OR (($2->>'origin')::int=0 AND (SELECT count(*) FROM origins)=1)
)
SELECT jsonb_build_object('origin',o,'path',p,'label',l,'folder',d,'leaf',f,'file',id,'count',n)
FROM (
 SELECT origin_id o,'' p,name l,true d,false f,NULL::int id,0 n
 FROM origins WHERE ($2->>'origin')::int=0 AND (SELECT count(*) FROM origins)>1
 UNION ALL
 SELECT origin_id,path,label,folder,leaf,file_id,generations FROM node
 WHERE origin_id=(SELECT origin_id FROM src) AND parent=($2->>'path')
) results ORDER BY d DESC,l,o LIMIT 101 OFFSET ($2->>'offset')::bigint
