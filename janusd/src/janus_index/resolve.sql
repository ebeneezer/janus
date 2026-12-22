-- SPDX-License-Identifier: GPL-3.0-or-later
ANALYZE pg_temp.paths;
CREATE TEMP TABLE unique_paths ON COMMIT DROP AS
 SELECT origin_id,path_bytes,min(file_id) fresh
 FROM pg_temp.paths GROUP BY origin_id,path_bytes;
ANALYZE pg_temp.unique_paths;
CREATE TEMP TABLE resolved ON COMMIT DROP AS
 SELECT u.*,coalesce(old.file_id,u.fresh) AS actual
 FROM pg_temp.unique_paths u LEFT JOIN LATERAL (
 SELECT file_id FROM catalog.file_path p
 WHERE p.origin_id=u.origin_id AND p.path_bytes=u.path_bytes LIMIT 1
 ) old ON true;
INSERT INTO catalog.file_path
 SELECT actual,origin_id,path_bytes FROM pg_temp.resolved WHERE actual=fresh;
INSERT INTO catalog.file_version
 SELECT version_id,actual,attr_id,payload_id,stored_size,mtime_ns,ctime_ns,atime_ns,birthtime_ns,link_source
 FROM pg_temp.versions JOIN pg_temp.paths USING(file_id)
 JOIN pg_temp.resolved USING(origin_id,path_bytes);
