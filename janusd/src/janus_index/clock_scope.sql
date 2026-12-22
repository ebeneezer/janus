-- SPDX-License-Identifier: GPL-3.0-or-later
-- Scope includes ancestors of changed paths, even for removals.
CREATE TEMP TABLE clock_scope ON COMMIT DROP AS
 SELECT origin_id,path FROM updated WHERE folder
 UNION SELECT origin_id,'' FROM scope;
CREATE UNIQUE INDEX ON clock_scope(origin_id,path);
ANALYZE clock_scope;
