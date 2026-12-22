-- SPDX-License-Identifier: GPL-3.0-or-later
DELETE FROM facts f USING touched t WHERE f.file_id=t.file_id;
INSERT INTO facts
 SELECT n.origin_id,v.file_id,v.version_id,v.attr_id,
 fold(concat_ws(chr(10),n.path,n.generations,v.stored_size,v.mtime_ns,v.ctime_ns,v.atime_ns,
 v.birthtime_ns,readable(v.mtime_ns),readable(v.ctime_ns),readable(v.atime_ns),readable(v.birthtime_ns),
 display_bytes(v.link_source),p.num_chunks,p.size_bytes,p.compressed_bytes))
 FROM (SELECT DISTINCT version_id FROM live) l JOIN file_version v USING(version_id)
 JOIN path_state n USING(file_id) LEFT JOIN payload p USING(payload_id)
 WHERE n.leaf;
