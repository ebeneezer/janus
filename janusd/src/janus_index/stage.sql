-- SPDX-License-Identifier: GPL-3.0-or-later
SET LOCAL search_path=pg_catalog,janus_browse,catalog,pg_temp;
SET LOCAL jit=off;
SET LOCAL lock_timeout='3s';
SET LOCAL work_mem='64MB';
SET LOCAL timezone='UTC';
CREATE TEMP TABLE change_head(repo_id int PRIMARY KEY,generation_id bigint) ON COMMIT DROP;
CREATE TEMP TABLE wanted(archive_id int PRIMARY KEY) ON COMMIT DROP;
