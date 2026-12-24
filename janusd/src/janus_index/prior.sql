-- SPDX-License-Identifier: GPL-3.0-or-later
-- One source can alternate small and large jobs. Choose by shared metadata.
WITH recent AS MATERIALIZED (
 SELECT archive_id FROM catalog.archive WHERE origin_id=$1 AND NOT checkpoint
 AND (coalesce(substring(comment_bytes from 1 for 9)=convert_to('janus-v1:','UTF8'),false)=$3)
 ORDER BY started_at DESC,archive_id DESC LIMIT 8
), previous AS (
 SELECT archive_id FROM recent JOIN catalog.archive_block USING(archive_id)
 JOIN catalog.item_block USING(block_id)
 JOIN (SELECT DISTINCT decode(h,'hex') metadata_chunk FROM unnest($2::text[]) h) chunks USING(metadata_chunk)
 GROUP BY archive_id ORDER BY sum(item_count) DESC,archive_id DESC LIMIT 1
)
SELECT coalesce(jsonb_agg(jsonb_build_array(encode(metadata_chunk,'hex'),b.block_id,
 byte_start,byte_end,item_count) ORDER BY first_entry),'[]'::jsonb)
FROM previous JOIN catalog.archive_block USING(archive_id)
JOIN catalog.item_block b USING(block_id)
