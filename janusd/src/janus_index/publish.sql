-- SPDX-License-Identifier: GPL-3.0-or-later
INSERT INTO generation_archive(generation_id,archive_id)
 SELECT generation_id,archive_id FROM change_head CROSS JOIN wanted ON CONFLICT DO NOTHING;
CREATE TEMP TABLE changed ON COMMIT DROP AS
 SELECT p.archive_id FROM published p JOIN change_head USING(repo_id)
 WHERE NOT EXISTS(SELECT FROM wanted w WHERE p.archive_id=w.archive_id)
 UNION ALL SELECT archive_id FROM wanted w WHERE NOT EXISTS(SELECT FROM published p WHERE p.archive_id=w.archive_id);
DELETE FROM published p USING change_head h WHERE p.repo_id=h.repo_id;
INSERT INTO published SELECT a.* FROM current_archive a JOIN change_head USING(repo_id,generation_id);
DELETE FROM snapshot s USING change_head h WHERE s.repo_id=h.repo_id;
INSERT INTO snapshot SELECT repo_id,name,borg_id,generation_id FROM repository JOIN change_head USING(repo_id);
DO $$
BEGIN
 IF EXISTS(SELECT archive_id FROM published JOIN change_head USING(repo_id) EXCEPT SELECT * FROM wanted)
 OR EXISTS(SELECT * FROM wanted EXCEPT SELECT archive_id FROM published JOIN change_head USING(repo_id))
 THEN RAISE EXCEPTION 'invalid membership'; END IF;
END $$;
CREATE TEMP TABLE impacted ON COMMIT DROP AS
 SELECT DISTINCT block_id FROM changed JOIN archive_block USING(archive_id);
CREATE UNIQUE INDEX ON impacted(block_id);
ANALYZE impacted;
DELETE FROM blocks b USING impacted i WHERE b.block_id=i.block_id;
INSERT INTO blocks SELECT block_id,count(*)::int FROM impacted
 JOIN archive_block USING(block_id) JOIN published USING(archive_id) GROUP BY block_id;
