-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT e.aid,CAST((SELECT count(*) FROM j_entry x WHERE x.rid=e.rid AND x.aid=e.aid
 AND x.fid=e.fid AND x.ordinal<e.ordinal) AS SIGNED),f.raw,CAST(COALESCE(e.bytes,0) AS SIGNED),e.mtime,
 CASE WHEN e.bytes IS NULL AND (e.mode>>12)=8 THEN e.meta END,e.rid,e.ordinal
FROM pins p JOIN j_entry e ON e.rid=p.rid AND e.aid=p.aid
JOIN j_file f ON f.fid=e.fid
WHERE p.available IS NOT NULL AND f.path=? AND e.fid=? AND e.aid=? AND e.ordinal=?
