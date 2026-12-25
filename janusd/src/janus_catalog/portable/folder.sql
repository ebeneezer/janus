-- SPDX-License-Identifier: GPL-3.0-or-later
-- No partial directory after pruning. Rank only occurrences in the pinned
-- source inventory, excluding all paths added by later publications.
SELECT s.aid,s.ordinal,f.raw,CAST(COALESCE(s.bytes,0) AS SIGNED),s.mtime FROM (
 SELECT e.aid,e.ordinal,e.fid,e.bytes,e.mtime,
 ROW_NUMBER() OVER(PARTITION BY e.fid ORDER BY p.started DESC,p.aid DESC,e.ordinal DESC) AS position_in_file
 FROM pins p JOIN j_entry e ON e.rid=p.rid AND e.aid=p.aid
 JOIN j_file x ON x.fid=e.fid
 WHERE NOT EXISTS (SELECT 1 FROM pins WHERE available IS NULL)
 AND (?=1 OR x.path=? OR INSTR(x.path,?)=1)
) s JOIN j_file f ON f.fid=s.fid WHERE s.position_in_file=1 LIMIT ?
