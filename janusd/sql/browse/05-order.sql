-- SPDX-License-Identifier: GPL-3.0-or-later
SET maintenance_work_mem='512MB';
CREATE INDEX origin_files ON janus_browse.facts(origin_id,file_id);
CLUSTER janus_browse.facts USING origin_files;
ANALYZE janus_browse.facts;
