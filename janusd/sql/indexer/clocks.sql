-- SPDX-License-Identifier: GPL-3.0-or-later
-- Run with psql after projection.sql. The writer uses the same advisory lock.
SET lock_timeout='3s';
SELECT pg_advisory_lock(656908733);
ALTER TABLE janus_browse.totals ADD COLUMN IF NOT EXISTS latest_ns bigint;
GRANT UPDATE (latest_ns) ON janus_browse.totals TO janusd_indexer;
BEGIN;
SET LOCAL search_path=pg_catalog,janus_browse,catalog,pg_temp;
SET LOCAL jit=off;
SET LOCAL work_mem='128MB';
CREATE TEMP TABLE clock_scope ON COMMIT DROP AS SELECT origin_id,path FROM totals;
CREATE UNIQUE INDEX ON clock_scope(origin_id,path);
ANALYZE clock_scope;
\ir ../../src/janus_index/clocks.sql
COMMIT;
SELECT pg_advisory_unlock(656908733);
RESET lock_timeout;
