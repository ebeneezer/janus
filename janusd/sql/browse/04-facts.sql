-- SPDX-License-Identifier: GPL-3.0-or-later
CREATE FUNCTION readable(ns bigint) RETURNS text LANGUAGE sql STABLE STRICT PARALLEL SAFE
 AS $$SELECT (to_timestamp(ns/1000000000.0) AT TIME ZONE 'UTC')::text$$;
CREATE TABLE facts AS
 SELECT n.origin_id,v.file_id,v.version_id,v.attr_id,
 fold(concat_ws(chr(10),n.path,n.generations,v.stored_size,v.mtime_ns,v.ctime_ns,v.atime_ns,
 v.birthtime_ns,readable(v.mtime_ns),readable(v.ctime_ns),readable(v.atime_ns),readable(v.birthtime_ns),
 display_bytes(v.link_source),p.num_chunks,p.size_bytes,p.compressed_bytes)) doc
 FROM file_version v JOIN node n USING(file_id) LEFT JOIN payload p USING(payload_id)
 WHERE n.leaf AND EXISTS(SELECT FROM member m JOIN blocks b USING(block_id) WHERE m.version_id=v.version_id);
ALTER TABLE facts ADD PRIMARY KEY(version_id);
CREATE INDEX file_facts ON facts(file_id);
ANALYZE facts;
ANALYZE archive_text;
ANALYZE attr_text;
COMMIT;
