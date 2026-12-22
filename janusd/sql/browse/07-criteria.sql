-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN;
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
SET LOCAL work_mem='180MB';
SET LOCAL maintenance_work_mem='512MB';
SET LOCAL jit=off;
CREATE TABLE criteria AS
 SELECT n.origin_id,n.file_id,v.version_id,v.attr_id,n.generations,fold(n.label) label,
 fold(n.path) path,coalesce(v.stored_size,p.size_bytes) size,v.mtime_ns, a.mode>>12 kind
 FROM node n JOIN file_version v USING(file_id) JOIN attributes a USING(attr_id)
 LEFT JOIN payload p USING(payload_id)
 WHERE EXISTS(SELECT FROM member m JOIN blocks b USING(block_id) WHERE m.version_id=v.version_id);
CREATE INDEX by_label ON criteria(label text_pattern_ops);
CREATE INDEX by_location ON criteria(path text_pattern_ops);
CREATE INDEX by_size ON criteria(size);
CREATE INDEX by_mtime ON criteria(mtime_ns);
CREATE INDEX by_count ON criteria(generations);
CREATE INDEX by_version ON criteria(version_id);
CREATE INDEX by_identity ON criteria(attr_id);
CREATE INDEX by_origin ON criteria(origin_id,file_id);
ANALYZE criteria;
COMMIT;
