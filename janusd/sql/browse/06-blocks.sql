-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN;
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
SET LOCAL work_mem='180MB';
SET LOCAL maintenance_work_mem='512MB';
SET LOCAL jit=off;
CREATE TABLE block_files AS SELECT block_id,f.file_id FROM member JOIN facts f USING(version_id);
CREATE INDEX block_files_lookup ON block_files (block_id,file_id);
CREATE TABLE folders AS SELECT file_id,origin_id,path,fold(label) label FROM node WHERE folder ORDER BY origin_id,path;
CREATE INDEX dir_search ON folders(origin_id,path);
ANALYZE block_files;
ANALYZE folders;
COMMIT;
