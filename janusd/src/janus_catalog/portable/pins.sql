-- SPDX-License-Identifier: GPL-3.0-or-later
-- A requested occurrence must belong both to the pinned generation and
-- to a still available archive. Retain absent archives for completeness checks.
WITH pins AS (
 SELECT a.rid,a.aid,a.started,g.aid AS available
 FROM j_repo r
 JOIN j_gen p ON p.rid=r.rid
 JOIN j_archive a ON a.rid=p.rid AND a.aid=p.aid
 LEFT JOIN j_gen g ON g.rid=r.rid AND g.generation=r.generation AND g.aid=p.aid
 WHERE r.name=? AND p.generation=? AND a.oid=?
)
