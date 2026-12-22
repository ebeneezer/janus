-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT jsonb_build_object('archive',encode(a.borg_id,'hex'),'name',display_bytes(a.archive_name),
 'started',a.started_at,'ordinal',ab.first_entry+m.item_no,'size',c.size::text,
 'matched',CASE WHEN ($2::jsonb->>'filter')='' THEN true ELSE
 strpos(f.doc,fold($2->>'filter'))>0 OR strpos(atx.doc,fold($2->>'filter'))>0 OR strpos(ax.doc,fold($2->>'filter'))>0 END,
 'mode',((t.mode>>9)&7)::text||((t.mode>>6)&7)||((t.mode>>3)&7)||(t.mode&7),'user',display_bytes(t.user_name),'group',display_bytes(t.group_name),
 'uid',t.uid::text,'gid',t.gid::text,'mtime',v.mtime_ns::text)
FROM node n JOIN origin o USING(origin_id)
JOIN file_version v ON v.file_id=n.file_id JOIN attributes t ON t.attr_id=v.attr_id
JOIN member m ON m.version_id=v.version_id JOIN archive_block ab ON ab.block_id=m.block_id
JOIN published a ON a.archive_id=ab.archive_id AND a.origin_id=o.origin_id
LEFT JOIN facts f ON f.version_id=v.version_id LEFT JOIN attr_text atx ON atx.attr_id=v.attr_id
LEFT JOIN archive_text ax ON ax.archive_id=a.archive_id
JOIN criteria c ON c.version_id=v.version_id
WHERE @CONDITIONS@ AND @ARCHIVED@ AND o.repo_id=$1 AND n.file_id=($2::jsonb->>'file')::int
ORDER BY CASE WHEN ($2->>'filter')<>'' THEN (strpos(f.doc,fold($2->>'filter'))>0 OR strpos(atx.doc,fold($2->>'filter'))>0 OR strpos(ax.doc,fold($2->>'filter'))>0) END DESC NULLS LAST,
 a.started_at DESC,a.borg_id DESC,ab.first_entry+m.item_no DESC
LIMIT 101 OFFSET ($2->>'offset')::bigint
