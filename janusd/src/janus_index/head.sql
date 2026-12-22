-- SPDX-License-Identifier: GPL-3.0-or-later
WITH switched AS (
 UPDATE catalog.repository SET manifest_id=decode($3,'hex')
 WHERE repo_id=$1 AND manifest_id=decode($2,'hex') RETURNING *
), gen AS (
 INSERT INTO catalog.catalog_generation(repo_id,manifest_id)
 SELECT repo_id,manifest_id FROM switched
 ON CONFLICT(repo_id,manifest_id) DO UPDATE SET manifest_id=excluded.manifest_id
 RETURNING repo_id,generation_id
), head AS (
 INSERT INTO change_head SELECT * FROM gen RETURNING *
), inventory AS (
 INSERT INTO wanted SELECT archive_id FROM unnest($4::text[]) h
 JOIN catalog.archive a ON a.borg_id=decode(h,'hex')
 JOIN catalog.origin USING(origin_id)
 JOIN head USING(repo_id) WHERE NOT checkpoint RETURNING *
)
SELECT (SELECT count(*) FROM published p WHERE p.repo_id=h.repo_id
 AND NOT EXISTS(SELECT FROM inventory i WHERE i.archive_id=p.archive_id)),
 (SELECT count(*) FROM inventory) FROM head h
