-- SPDX-License-Identifier: GPL-3.0-or-later
-- Only the order of retained blocks matters for the latest file version.
CREATE TEMP TABLE former ON COMMIT DROP AS SELECT * FROM tip;
DELETE FROM tip t USING impacted i WHERE t.block_id=i.block_id;
INSERT INTO tip
 SELECT DISTINCT ON(block_id) block_id,a.origin_id,a.archive_id,first_entry,started_at,a.borg_id
 FROM impacted JOIN archive_block USING(block_id) JOIN published a USING(archive_id)
 ORDER BY block_id,started_at DESC,a.borg_id DESC,first_entry DESC;
CREATE TEMP TABLE dirty ON COMMIT DROP AS
 WITH retained AS (
  SELECT block_id,origin_id,(a.archive_id,a.first_entry)<>(b.archive_id,b.first_entry) moved,
  row_number() OVER(PARTITION BY origin_id ORDER BY a.started_at,a.borg_id,a.first_entry) prior,
  row_number() OVER(PARTITION BY origin_id ORDER BY b.started_at,b.borg_id,b.first_entry) current
  FROM former a JOIN tip b USING(block_id,origin_id)
 ), reordered AS (
  SELECT origin_id,prior,lag(prior) OVER(PARTITION BY origin_id ORDER BY current) predecessor
  FROM retained WHERE moved
 )
 SELECT block_id FROM former FULL JOIN tip USING(block_id) WHERE former.block_id IS NULL OR tip.block_id IS NULL
 UNION ALL
 -- If movers preserve their order, only stationary blocks they pass
 -- can change winners. Otherwise re-evaluate every moving block.
 SELECT block_id FROM retained WHERE (NOT moved AND prior<>current)
 OR (moved AND origin_id IN (SELECT origin_id FROM reordered WHERE prior<predecessor));
CREATE UNIQUE INDEX ON dirty(block_id);
ANALYZE dirty;
