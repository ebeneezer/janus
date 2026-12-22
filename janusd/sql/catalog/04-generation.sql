-- SPDX-License-Identifier: GPL-3.0-or-later
-- Extend the experimental catalog. The live manifest stays the only pointer.
BEGIN ISOLATION LEVEL REPEATABLE READ;
SET LOCAL lock_timeout='2s';
SET LOCAL statement_timeout='30s';
SET LOCAL search_path=catalog,pg_catalog;
CREATE TABLE catalog_generation (
 generation_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
 repo_id int NOT NULL REFERENCES repository,
 manifest_id bytea NOT NULL,
 registered_at timestamptz NOT NULL DEFAULT transaction_timestamp(),
 UNIQUE(repo_id,manifest_id)
);
CREATE TABLE generation_archive (
 generation_id bigint NOT NULL REFERENCES catalog_generation,
 archive_id int NOT NULL REFERENCES archive,
 PRIMARY KEY (generation_id,archive_id)
);
CREATE INDEX archive_generations ON generation_archive(archive_id,generation_id);
INSERT INTO catalog_generation(repo_id,manifest_id)
 SELECT repo_id,manifest_id FROM repository;
INSERT INTO generation_archive
 SELECT g.generation_id,a.archive_id FROM catalog_generation g
 JOIN origin USING(repo_id) JOIN archive a USING(origin_id) WHERE NOT a.checkpoint;
CREATE VIEW current_archive AS
 SELECT r.repo_id,g.generation_id,a.*
 FROM repository r JOIN catalog_generation g USING (repo_id,manifest_id)
 JOIN generation_archive ga USING(generation_id)
 JOIN archive a USING(archive_id) JOIN origin o ON o.origin_id=a.origin_id AND o.repo_id=r.repo_id
 WHERE NOT a.checkpoint;
DO $$
BEGIN
 IF (SELECT count(*) FROM current_archive)<>(SELECT count(*) FROM archive WHERE NOT checkpoint)
 OR EXISTS(SELECT FROM current_archive a LEFT JOIN (
    SELECT archive_id, sum(b.item_count) total FROM archive_block JOIN item_block b USING(block_id)
    GROUP BY archive_id
 ) t USING(archive_id) WHERE coalesce(t.total,0)<>a.entry_count) THEN
  RAISE EXCEPTION 'incomplete snapshot';
 END IF;
END $$;
COMMIT;
