-- SPDX-License-Identifier: GPL-3.0-or-later
-- Read projection of one published catalog snapshot. Source rows stay intact.
BEGIN ISOLATION LEVEL REPEATABLE READ;
SET LOCAL jit = off;
SET LOCAL lock_timeout = '3s';
SET LOCAL work_mem = '180MB';
SET LOCAL maintenance_work_mem = '512MB';
SET LOCAL statement_timeout = '20min';
CREATE SCHEMA janus_browse;
SET LOCAL search_path=janus_browse,catalog,pg_catalog;
CREATE FUNCTION display_bytes(b bytea) RETURNS text LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL UNSAFE AS $$
BEGIN
 RETURN replace(convert_from(b,'UTF8'),chr(92),chr(92)||chr(92));
EXCEPTION WHEN character_not_in_repertoire OR untranslatable_character THEN
 RETURN encode(b,'escape');
END $$;
CREATE TABLE snapshot AS SELECT r.repo_id,r.name,r.borg_id,g.generation_id
 FROM repository r JOIN catalog_generation g USING(repo_id,manifest_id);
CREATE TABLE published AS SELECT * FROM current_archive;
ALTER TABLE published ADD PRIMARY KEY(archive_id);
CREATE TABLE blocks AS SELECT block_id,count(*)::int AS n
 FROM archive_block JOIN published USING(archive_id) GROUP BY block_id;
ALTER TABLE blocks ADD PRIMARY KEY(block_id);
ANALYZE blocks;
CREATE TABLE occurrences AS
 SELECT v.file_id, sum(b.n)::bigint AS generations, bool_or((a.mode>>12)=4) AS folder,
 bool_or((a.mode>>12)<>4) AS leaf
 FROM blocks b JOIN member m USING(block_id)
 JOIN file_version v USING(version_id) JOIN attributes a USING(attr_id)
 GROUP BY v.file_id;
ALTER TABLE occurrences ADD PRIMARY KEY(file_id);
ANALYZE occurrences;
