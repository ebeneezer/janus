-- SPDX-License-Identifier: GPL-3.0-or-later
-- In C collation a folder and descendant keys fall between p/ and p0.
-- Count the folder itself, excluding synthetic origin roots.
CREATE TABLE totals AS
 WITH dirs AS (
  SELECT origin_id,path FROM folders
  UNION ALL SELECT origin_id,'' FROM origin
 ), events AS (
 SELECT origin_id,path,edge,
 CASE WHEN edge=1 THEN CASE WHEN path='' THEN NULL ELSE path||'0' END
      WHEN path='' THEN '' ELSE path||'/' END AS token,
 CASE WHEN edge=-1 THEN coalesce(files,0) ELSE 0 END AS files,
 CASE WHEN edge=-1 AND path<>'' THEN 1 ELSE 0 END AS dirs,
 CASE WHEN edge=-1 THEN coalesce(bytes,0) ELSE 0 END AS bytes
 FROM dirs LEFT JOIN direct_members USING(origin_id,path) CROSS JOIN (VALUES(-1),(1)) t(edge)
 ), cumulative AS (
 SELECT origin_id,path,edge,sum(files) OVER w AS f,sum(dirs) OVER w AS d,sum(bytes) OVER w AS b
 FROM events WINDOW w AS (PARTITION BY origin_id ORDER BY token COLLATE "C" NULLS LAST
 ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING)
 )
 SELECT origin_id,path,sum(edge*f)::bigint files,sum(edge*d)::bigint folders,sum(edge*b)::bigint bytes
 FROM cumulative GROUP BY origin_id,path;
ALTER TABLE totals ADD PRIMARY KEY(origin_id,path);
ANALYZE totals;
DO $$
BEGIN
 IF EXISTS(SELECT 1 FROM totals WHERE files<0 OR folders<0 OR bytes<0)
 OR (SELECT sum(files) FROM totals WHERE path='')<>(SELECT count(*) FROM node WHERE leaf AND NOT folder)
 THEN RAISE EXCEPTION 'subtree count mismatch'; END IF;
END $$;
COMMIT;
