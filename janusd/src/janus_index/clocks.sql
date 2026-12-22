-- SPDX-License-Identifier: GPL-3.0-or-later
-- Discard old maxima in changed branches. Reuse unchanged child totals.
CREATE TEMP TABLE clocks ON COMMIT DROP AS
 SELECT d.origin_id,d.path,
 length(d.path)-length(replace(d.path,'/',''))+(d.path<>'')::int AS depth,
 max(CASE WHEN NOT n.folder THEN v.mtime_ns
          ELSE greatest(v.mtime_ns,CASE WHEN dirty.path IS NULL THEN t.latest_ns END) END) AS stamp
 FROM clock_scope d
 LEFT JOIN path_state n ON n.origin_id=d.origin_id AND n.parent=d.path
 LEFT JOIN choice c USING(file_id)
 LEFT JOIN file_version v USING(version_id)
 LEFT JOIN clock_scope dirty ON n.folder AND dirty.origin_id=n.origin_id AND dirty.path=n.path
 LEFT JOIN totals t ON n.folder AND t.origin_id=n.origin_id AND t.path=n.path
 GROUP BY d.origin_id,d.path;
CREATE UNIQUE INDEX ON clocks(origin_id,path);
CREATE INDEX ON clocks(depth);
ANALYZE clocks;
DO $$
DECLARE level_no integer;
BEGIN
 FOR level_no IN REVERSE coalesce((SELECT max(depth) FROM clocks),0)..1 LOOP
  UPDATE clocks p SET stamp=greatest(p.stamp,k.newest)
  FROM (
   SELECT origin_id,CASE WHEN depth=1 THEN ''
    ELSE left(path,length(path)-strpos(reverse(path),'/')) END AS parent,
    max(stamp) AS newest FROM clocks WHERE depth=level_no GROUP BY 1,2
  ) k WHERE p.origin_id=k.origin_id AND p.path=k.parent AND p.stamp IS DISTINCT FROM greatest(p.stamp,k.newest);
 END LOOP;
END $$;
UPDATE totals t SET latest_ns=c.stamp FROM clocks c
 WHERE t.origin_id=c.origin_id AND t.path=c.path AND t.latest_ns IS DISTINCT FROM c.stamp;
