-- SPDX-License-Identifier: GPL-3.0-or-later
-- One indexed lookup per origin. Never aggregate the tree at request time.
SELECT coalesce(jsonb_object_agg(name,metrics),'{}'::jsonb)
FROM (
 SELECT s.name,jsonb_build_object(
 'generation',s.generation_id::text,'files',coalesce(sum(t.files),0),'bytes',coalesce(sum(t.bytes),0)::text,'latest_ns',max(t.latest_ns)::text,
 'written',(SELECT max(coalesce(a.ended_at,a.started_at)) FROM published a WHERE a.repo_id=s.repo_id)
 ) metrics
 FROM snapshot s LEFT JOIN origin o USING(repo_id)
 LEFT JOIN totals t ON t.origin_id=o.origin_id AND t.path=''
 GROUP BY s.name,s.repo_id,s.generation_id
) summaries
