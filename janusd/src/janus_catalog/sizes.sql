-- SPDX-License-Identifier: GPL-3.0-or-later
-- Join only the requested page to the generation's precomputed size projection.
WITH page_items AS MATERIALIZED (
 SELECT item,row_number() OVER() seq FROM (@PAGE@) p(item)
)
SELECT item||jsonb_build_object(
 'files',CASE WHEN (item->>'folder')::boolean THEN t.files ELSE 1 END,
 'folders',coalesce(t.folders,0),'latest_ns',t.latest_ns::text,
 'latest', CASE WHEN a.borg_id IS NOT NULL THEN jsonb_build_object('archive',encode(a.borg_id,'hex'),'ordinal',l.ordinal,'started',a.started_at) END,
 'bytes',coalesce(t.bytes,l.bytes,0)::text)
FROM page_items
LEFT JOIN totals t ON t.origin_id=(item->>'origin')::integer AND t.path=item->>'path'
 AND (item->>'folder')::boolean
LEFT JOIN latest l ON l.file_id=(item->>'file')::integer
LEFT JOIN published a ON a.archive_id=l.archive_id
ORDER BY seq
