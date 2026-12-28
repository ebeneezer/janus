-- SPDX-License-Identifier: GPL-3.0-or-later
-- Count earlier members of this exact byte path only in its pinned archive.
SELECT encode(s.borg_id,'hex'),
 CASE WHEN s.ordinal=0 THEN 0 ELSE (
  SELECT count(*) FROM file_version v JOIN member m USING(version_id)
  JOIN archive_block b USING(block_id)
  WHERE v.file_id=s.file_id AND b.archive_id=s.archive_id
  AND b.first_entry+m.item_no<s.ordinal
 ) END, f.path_bytes,
 CASE WHEN c.kind=8 AND c.size IS NULL THEN (
  SELECT d.size FROM file_version alias
  JOIN file_path p ON p.path_bytes=alias.link_source AND p.origin_id=$3
  JOIN file_version v ON v.file_id=p.file_id
  JOIN member m ON m.version_id=v.version_id JOIN archive_block b USING(block_id)
  JOIN criteria d ON d.version_id=v.version_id
  WHERE alias.version_id=s.version_id AND b.archive_id=s.archive_id AND d.kind=8
  AND b.first_entry+m.item_no<s.ordinal
 ) ELSE coalesce(c.size,0)::bigint END,c.mtime_ns
FROM chosen s JOIN criteria c ON c.version_id=s.version_id
JOIN file_path f ON f.file_id=s.file_id AND f.origin_id=$3
