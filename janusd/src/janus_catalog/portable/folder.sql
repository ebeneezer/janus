-- SPDX-License-Identifier: GPL-3.0-or-later
-- Older occurrences of the selected path within the same archive are skipped by the exporter.
SELECT s.aid,CAST(s.skipped AS SIGNED),f.raw,CAST(COALESCE(s.bytes,0) AS SIGNED),s.mtime,
 CASE WHEN s.bytes IS NULL AND (s.mode>>12)=8 THEN e.meta END,s.rid,s.ordinal FROM (
 SELECT e.rid,e.aid,e.ordinal,e.fid,e.bytes,e.mtime,e.mode,
 ROW_NUMBER() OVER(PARTITION BY e.fid,e.aid ORDER BY e.ordinal)-1 AS skipped,
 ROW_NUMBER() OVER(PARTITION BY e.fid ORDER BY p.started DESC,p.aid DESC,e.ordinal DESC) AS position_in_file
 FROM pins p JOIN j_entry e ON e.rid=p.rid AND e.aid=p.aid
 JOIN j_file x ON x.fid=e.fid
 WHERE NOT EXISTS (SELECT 1 FROM pins WHERE available IS NULL)
 AND (?=1 OR x.path=? OR INSTR(x.path,?)=1)
) s JOIN j_file f ON f.fid=s.fid
LEFT JOIN j_entry e ON s.bytes IS NULL AND (s.mode>>12)=8
 AND e.rid=s.rid AND e.aid=s.aid AND e.ordinal=s.ordinal
WHERE s.position_in_file=1 LIMIT ?
