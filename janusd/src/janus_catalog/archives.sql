-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT jsonb_build_object('id',encode(borg_id,'hex'),'name',display_bytes(archive_name),
 'started',started_at,'origin',origin_id)
FROM published WHERE repo_id=$1 ORDER BY started_at DESC,borg_id DESC
LIMIT 101 OFFSET ($2::jsonb->>'offset')::bigint
