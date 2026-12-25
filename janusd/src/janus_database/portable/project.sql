-- SPDX-License-Identifier: GPL-3.0-or-later
INSERT INTO j_node(fid,oid,folder,leaf,versions,aid,ordinal,files,folders,bytes,latest_ns)
WITH RECURSIVE ranked AS (
 SELECT e.fid,e.aid,e.ordinal,e.bytes,e.mtime,
 ROW_NUMBER() OVER(PARTITION BY fid ORDER BY a.started DESC,e.aid DESC,ordinal DESC) AS rn,
 COUNT(*) OVER(PARTITION BY fid) AS versions,
 MAX(CASE WHEN mode>>12=4 THEN 1 ELSE 0 END) OVER(PARTITION BY fid) AS folder,
 MAX(CASE WHEN mode>>12=4 THEN 0 ELSE 1 END) OVER(PARTITION BY fid) AS leaf
 FROM j_repo r JOIN j_gen g USING(rid,generation) JOIN j_archive a USING(rid,aid)
 JOIN j_entry e USING(rid,aid) WHERE r.rid=?
), tree(fid) AS (
 SELECT fid FROM ranked WHERE rn=1
 UNION
 SELECT f.fid FROM j_repo r JOIN j_gen g USING(rid,generation) JOIN j_archive a USING(rid,aid)
 JOIN j_file f USING(oid) WHERE f.pid IS NULL AND r.rid=?
 UNION
 SELECT f.pid FROM tree JOIN j_file f USING(fid) WHERE f.pid IS NOT NULL
), parents AS (
 SELECT DISTINCT pid FROM tree JOIN j_file USING(fid)
), nodes AS (
 SELECT f.fid,f.oid,f.pid,r.aid,r.ordinal,COALESCE(r.versions,0) AS versions,
 CASE WHEN p.pid IS NOT NULL OR r.folder=1 OR f.pid IS NULL THEN 1 ELSE 0 END AS folder,
 COALESCE(r.leaf,0) AS leaf,COALESCE(r.bytes,0) AS bytes,r.mtime
 FROM tree JOIN j_file f USING(fid)
 LEFT JOIN parents p ON p.pid=f.fid LEFT JOIN ranked r ON r.fid=f.fid AND r.rn=1
)
, spread(fid,pid,files,folders,bytes,mtime) AS (
 SELECT fid,pid,1-folder,CASE WHEN pid IS NULL THEN 0 ELSE folder END,
 CASE WHEN folder=1 THEN 0 ELSE bytes END,mtime FROM nodes
 UNION ALL
 SELECT f.fid,f.pid,s.files,s.folders,s.bytes,s.mtime FROM spread s JOIN j_file f ON f.fid=s.pid
), totals AS (
 SELECT fid,SUM(files) AS files,SUM(folders) AS folders,SUM(bytes) AS total,MAX(mtime) AS latest
 FROM spread GROUP BY fid
)
SELECT n.fid,n.oid,n.folder,n.leaf,n.versions,n.aid,n.ordinal,t.files,t.folders,t.total,t.latest
FROM nodes n JOIN totals t USING(fid)
