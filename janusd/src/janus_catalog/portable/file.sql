-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT e.aid,e.ordinal,f.raw,CAST(COALESCE(e.bytes,0) AS SIGNED),e.mtime
FROM pins p JOIN j_entry e ON e.rid=p.rid AND e.aid=p.aid
JOIN j_file f ON f.fid=e.fid
WHERE p.available IS NOT NULL AND f.path=? AND e.fid=? AND e.aid=? AND e.ordinal=?
